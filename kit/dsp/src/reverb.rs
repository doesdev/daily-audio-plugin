//! Reverberation: the sound of a room after the sound has stopped. A
//! base good enough that a plugin's own twist is what is heard, and
//! not the network (`docs/reverb.md` is why it is built this way).
//!
//! Two parts, eight channels wide throughout:
//!
//! - A diffuser: five steps, each a different delay on every channel,
//!   a shuffle with some channels turned over, and a Hadamard mix
//!   that spreads every echo over all eight. One echo in is 32,768
//!   out, with no feedback and so no ring of its own, which a row of
//!   allpass filters has.
//! - A loop: eight delay lines of unlike lengths fed back through a
//!   mix that scatters, which loses nothing: a Householder mix, then
//!   one more step like the diffuser's, a different delay on every
//!   channel and a Hadamard mix. With that step in it the loop is as
//!   even as one of sixteen lines and a plain mix, for under two
//!   thirds of the work. All the decay is in one filter on each
//!   line, whose loss in decibels is in proportion to the time once
//!   round, so every line dies away at the same rate and the time to
//!   fall 60 dB can be set, by pitch, in seconds.
//!
//! A few of the loop's lines can wander in length, slowly and each at
//! its own pace, which keeps any one pitch from standing out in a
//! long tail. Frozen, the loop loses nothing and takes nothing in.
//!
//! Before both, a predelay (`Reverb::set_predelay`) holds the sound
//! back for as long as it is asked to, none unless it is.
//!
//! What comes out is the room alone, with nothing of the sound that
//! went in: the plugin mixes the two. The filters' memory is in
//! doubles (`docs/quality.md`, "Doubles"). Nothing allocates after
//! `new`.

use crate::Svf;
use crate::bands::{abreast, wide};
use crate::early::{Early, Plan, Shape};
use crate::echoes::{Echoes, FirstEchoes, TONES, tone_hz};
use crate::oversample::{Half, PLAYING_DB, Taps, design};
use crate::swell::Swell;
use std::f64::consts::PI;

/// How many channels the diffuser and the loop are wide.
pub(crate) const N: usize = 8;
const STEPS: usize = 5;
// The longest delay of each diffuser step at a size of one, in
// seconds: each twice the last, so the echoes of one step fall
// between those of the next.
const STEP_SECS: [f32; STEPS] = [0.006, 0.012, 0.024, 0.048, 0.096];
// The longest delay of the step inside the loop, at a size of one, where a
// room falls soon. A loop holds as many pitches of its own a Hz as it is
// seconds long in all, and a small room gets most of them from this step:
// with one as small as the room, a quarter-size room that rang for two
// seconds was heard as the few pitches it had. Longer than this, a small
// dead room's first tenth of a second comes in lumps.
const SCATTER_SECS: f32 = 0.12;
// And how that goes with the size of a room smaller than that: one of a
// quarter the size has more than half of it.
const SCATTER_GOES: f32 = 0.4;
// What it is in a room that is to have no more pitches than its size
// gives it, and the least it is in any, for a size of one: in proportion
// to the size.
const SCATTER_FEW: f32 = 0.08;
// The longer a room rings the narrower each of its pitches is and the more
// of them it takes to fill it, so the step is this share of how long the
// room rings, where that is longer: of the middle of its times, and never
// more than so much of the shortest.
const SCATTER_RINGS: f32 = 0.1;
const SCATTER_SOONEST: f32 = 0.25;
const SCATTER_MOST: f32 = 0.68;
// It goes there by so much at a time, and fades from one length to the
// next: one that glided would bend the pitch of all it held.
const SCATTER_STEP: f32 = std::f32::consts::SQRT_2;
const REFIT_MS: f32 = 50.0;
// How long a stretch a room's first burst takes to go by, at a size of
// one, in seconds. Where once round the loop is longer, the tail is spread
// thinner than that burst, which would stand up over it: so as much of
// the sound as is over goes into the step that scatters instead. And each
// of that step's lines is no further from the next than the burst is long,
// or they would be heard one by one.
const BURST_SECS: f32 = 0.175;
// How far each mix turns two channels into one another, in degrees. At 45
// every echo goes evenly to all eight, and the fewer it is the more of it
// stays in one: a few echoes stand out, and the rest are under them. So far
// a room at its most sparse goes, in the diffuser at a size of one and in
// the loop, and in the diffuser how that goes with the size: a larger
// room's echoes are further apart as it is.
const EVEN: f32 = 45.0;
const SPARSE: (f32, f32) = (17.0, 26.0);
const SPARSE_GOES: f32 = 0.35;
// So that half way is about half way by echo density.
const SPARSE_BY: f32 = 0.6;
// The loop's lines at a size of one, shortest and longest.
const LOOP_SECS: (f32, f32) = (0.058, 0.120);
/// The smallest and largest room.
pub const SIZE: (f32, f32) = (0.25, 2.0);
/// The longest predelay, in milliseconds.
pub const PREDELAY_MS: f32 = 250.0;
/// How many pitches the decay is set at unless a plugin says
/// otherwise, and which: two octaves apart from the bottom of the
/// bass to the top of hearing.
pub const BANDS: usize = 5;
pub const DECAY_AT: [f32; BANDS] = [63.0, 250.0, 1000.0, 4000.0, 16_000.0];
/// The most points a decay can be set at.
pub const MOST: usize = 10;
/// The narrowest and widest a point can be, in octaves.
pub const WIDE: (f32, f32) = (0.25, 4.0);

/// How a point stands off the line the others make.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Stands {
    /// Rounded: half of it is within its width, and the further it
    /// stands off the line the wider it is heard.
    #[default]
    Bell,
    /// All but a trace of it is within its width, however far it stands
    /// off: what takes one ringing pitch out of a room and leaves the rest.
    /// `NOTCH` octaves if it is given no width.
    Notch,
    /// Level across its width, with a step at each edge: a stretch that
    /// rings for one time. `SHELF` octaves if it is given no width.
    Shelf,
}
/// How wide a notch and a shelf are when they are not told.
pub const NOTCH: f32 = 0.5;
pub const SHELF: f32 = 2.0;

/// One point of a room's decay: the seconds to fall 60 dB at a pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Where, in Hz.
    pub hz: f32,
    /// Seconds to fall 60 dB there.
    pub secs: f32,
    /// How wide the point reaches, in octaves, `WIDE.0` to `WIDE.1`;
    /// nought for a little over half the way between its neighbours,
    /// so that the fall between is near a straight line from one to
    /// the next. The lowest and highest points reach to the ends
    /// unless they are given a width.
    pub wide: f32,
    pub stands: Stands,
}

impl Point {
    /// A point as wide as its neighbours make it.
    pub fn at(hz: f32, secs: f32) -> Self {
        Self {
            hz,
            secs,
            wide: 0.0,
            stands: Stands::Bell,
        }
    }

    // How wide it is told to be, if it is to stand off the line at all.
    fn own_width(&self) -> Option<f64> {
        let given = self.wide.is_finite() && self.wide > 0.0;
        let wide = match (given, self.stands) {
            (true, _) => self.wide,
            (false, Stands::Bell) => return None,
            (false, Stands::Notch) => NOTCH,
            (false, Stands::Shelf) => SHELF,
        };
        Some(wide.clamp(WIDE.0, WIDE.1) as f64)
    }
}

/// The nearest two points of a decay may be let, in octaves.
pub const NEAREST: f32 = 1.0 / 24.0;

/// A room's decay by pitch: one to `MOST` points, lowest first, and
/// between them near a straight line, over pitch, in how fast it
/// falls. Each is kept a third of an octave or more over the one
/// before, or as much less as it is let (`as_near_as`), the lowest at
/// 20 Hz or over and the highest under what the rate can carry. Neighbours an octave or less apart whose times are
/// more than about four to one from each other are met less closely.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Decay {
    points: [Point; MOST],
    count: usize,
    // How close two of them may be, as a ratio.
    apart: f64,
}

impl Decay {
    /// These points, the first `MOST` of them. None at all is two
    /// seconds at every pitch.
    pub fn of(points: &[Point]) -> Self {
        let mut all = [Point::at(1000.0, 2.0); MOST];
        let count = points.len().clamp(1, MOST);
        all.iter_mut()
            .zip(points)
            .for_each(|(to, from)| *to = *from);
        Self {
            points: all,
            count,
            apart: APART,
        }
    }

    /// The same, with points let as near as this many octaves: a third
    /// unless it is said, and no nearer than `NEAREST`.
    pub fn as_near_as(self, octaves: f32) -> Self {
        // In this order, one that is not a number is the nearest there is.
        let octaves = (octaves as f64).max(NEAREST as f64);
        Self {
            apart: 2f64.powf(octaves).min(APART),
            ..self
        }
    }

    /// Points given as Hz and seconds, each as wide as its neighbours
    /// make it.
    pub fn at(points: &[(f32, f32)]) -> Self {
        let mut all = [Point::at(1000.0, 2.0); MOST];
        let count = points.len().min(MOST);
        for (to, (hz, secs)) in all.iter_mut().zip(points) {
            (to.hz, to.secs) = (*hz, *secs);
        }
        Self::of(&all[..count])
    }

    /// The points as they were given.
    pub fn points(&self) -> &[Point] {
        &self.points[..self.count]
    }
}

/// Seconds at each of `DECAY_AT`: what a room's decay is unless a
/// plugin draws its own.
impl From<[f32; BANDS]> for Decay {
    fn from(secs: [f32; BANDS]) -> Self {
        let points: [(f32, f32); BANDS] = std::array::from_fn(|k| (DECAY_AT[k], secs[k]));
        Self::at(&points)
    }
}

impl Default for Decay {
    fn default() -> Self {
        [2.4, 2.2, 2.0, 1.5, 0.8].into()
    }
}
// Above this rate a room runs at half the host's rate, or at a
// quarter above twice it, between two of the oversampler's half-band
// filters: nothing a room adds over 24 kHz is heard, and run at the
// host's own 96 kHz its work was twice what it is at 48, which is a
// tenth of a core.
const HIGHEST_OWN_RATE: f32 = 64_000.0;
const PLAYING_HALVINGS: usize = 2;
// More samples than those filters ever make it wait (`waits`).
const LONGEST_HELD: usize = 256;
// The most any style halves the rate it runs at, which one that ran
// at less than half of ours does at 384 kHz.
const MOST_HALVINGS: usize = 4;
// A line's length moves this share of the way to where it is wanted
// each sample: a change of size is a glide and not a click.
const GLIDE: f32 = 0.0005;
// In samples: more than the last place of the longest line there is.
const SLOWEST: f32 = 0.01;
// Every fourth line of a clean room's loop wanders, by up to this
// many milliseconds each way, at paces from this many hertz, each this
// much quicker than the last.
const WANDER: Wander = Wander {
    lines: N / 4,
    ms: 0.6,
    hz: 0.31,
    quicker: 1.37,
    jumps: false,
    goes: 1,
};
// The most any style's lines wander one way.
const MOST_WANDER_MS: f32 = 2.0;
// How long a room takes to go as its style is changed, and the new one
// to come.
const VEIL_MS: f32 = 25.0;
// And how long what its lines lose takes to go to something far from it.
const CROSS_MS: f32 = 10.0;

/// What a room is made of.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Style {
    /// A room with nothing of its own but its decay.
    #[default]
    Clean,
    /// A sheet of steel, two metres by one. It is dense from the first
    /// moment, and the top of a sound gets across it well before the
    /// bottom does: a tap on it is a chirp.
    Plate,
    /// A digital box of the late seventies: nothing over about 10 kHz,
    /// converters with twelve bits and a gain that steps, few echoes to
    /// begin with, and every line on the move a whole sample at a
    /// time, which roughens what it bends.
    Seventies,
    /// One of the eighties, held to recordings of a real one: all its top,
    /// clean, and with few enough echoes that they can be told apart for a
    /// tenth of a second or more. Its lines hardly move up to half way,
    /// and from there swing wide, until a held note is a slow chorus.
    Eighties,
}

#[derive(Debug, Clone, Copy)]
struct Wander {
    // How many of the lines do.
    lines: usize,
    ms: f32,
    hz: f32,
    quicker: f32,
    // Whether by whole samples, and not between them.
    jumps: bool,
    // How far that is part of the way up the setting: as the setting to
    // this power.
    goes: i32,
}

// What a style is made of.
struct Make {
    // How many of the diffuser's steps the sound goes through, and how
    // long they are against a clean room's.
    steps: usize,
    spread: f32,
    // Whether it has as many pitches of its own when it is small, or as
    // few as its size gives it: a sheet of steel has few, and so had the
    // boxes.
    full: bool,
    wander: Wander,
    // How sparse it is with nothing asked for (`Room::sparse`).
    sparse: f32,
    // The highest rate it runs at itself.
    highest: f32,
    // Where what it is given is cut off, under what its rate does.
    top: Option<f32>,
    words: bool,
    steel: bool,
}

impl Style {
    pub const ALL: [Self; 4] = [Self::Clean, Self::Plate, Self::Seventies, Self::Eighties];

    fn make(self) -> Make {
        let clean = Make {
            steps: STEPS,
            spread: 1.0,
            full: true,
            wander: WANDER,
            sparse: 0.0,
            highest: HIGHEST_OWN_RATE,
            top: None,
            words: false,
            steel: false,
        };
        let all = |ms, hz, jumps| Wander {
            lines: N,
            ms,
            hz,
            quicker: 1.11,
            jumps,
            goes: 1,
        };
        match self {
            Self::Clean => clean,
            Self::Plate => Make {
                spread: 0.45,
                full: false,
                steel: true,
                ..clean
            },
            Self::Seventies => Make {
                steps: 3,
                full: false,
                wander: all(1.3, 0.55, true),
                highest: 32_000.0,
                words: true,
                ..clean
            },
            Self::Eighties => Make {
                steps: 4,
                full: false,
                wander: Wander {
                    goes: 3,
                    ..all(1.8, 0.4, false)
                },
                sparse: 0.9,
                top: Some(20_000.0),
                ..clean
            },
        }
    }
}

// What a sheet of steel does to a wave on its way across. Its speed
// goes up with the root of its pitch, so the way over takes in
// proportion to one over that root: `sqrt(E h^2 / 12 rho (1 - nu^2))`
// is `STIFF` for steel half a millimetre thick, and a wave of turn w
// goes at `2 sqrt(STIFF w)` metres a second (Bilbao, "Electromechanical
// effects"). A row of first order allpasses is late in the same way
// where the number of them to an octave goes up with the root of
// their pitch too, and so they are put.
const STIFF: f64 = 0.764;
const SECTIONS: usize = 48;
// How far it is from what drives it to what hears it, by the shortest
// way and by the longest of the eight, in metres.
const ACROSS: (f64, f64) = (0.45, 1.6);
const STEEL_LOWEST_HZ: f64 = 30.0;
// How loud the first time across is against each time round after it. It
// comes all at once and they come one over another, so as loud as they
// are it is a lump at the front: a real plate comes up over about 8 ms
// and then runs level.
const FIRST_PASS: f32 = 0.5;

#[derive(Debug, Clone)]
struct Steel {
    turn: [[f32; N]; SECTIONS],
    was: [[f32; N]; SECTIONS],
    gave: [[f32; N]; SECTIONS],
}

impl Steel {
    fn new(rate: f32) -> Self {
        let mut turn = [[0.0; N]; SECTIONS];
        for lane in 0..N {
            // The ways are unlike each other and in no order.
            let along = ((lane * 5) % N) as f64 / (N - 1) as f64;
            let far = ACROSS.0 + (ACROSS.1 - ACROSS.0) * along;
            // The rows' lateness at w is 4.443 of this over its root.
            let many = far / (2.0 * STIFF.sqrt()) / 4.443;
            let lowest = (2.0 * PI * STEEL_LOWEST_HZ).sqrt();
            for (k, row) in turn.iter_mut().enumerate() {
                let root = lowest + (k as f64 + 0.5) / (2.0 * many);
                let half = root * root / (2.0 * rate as f64);
                // Past the top there is nothing left to hold back, and
                // the rest are a sample's wait each.
                row[lane] = match half < 0.45 * PI {
                    true => ((half.tan() - 1.0) / (half.tan() + 1.0)) as f32,
                    false => 0.0,
                };
            }
        }
        Self {
            turn,
            was: [[0.0; N]; SECTIONS],
            gave: [[0.0; N]; SECTIONS],
        }
    }

    fn reset(&mut self) {
        (self.was, self.gave) = ([[0.0; N]; SECTIONS], [[0.0; N]; SECTIONS]);
    }

    #[inline]
    fn next(&mut self, mut x: [f32; N]) -> [f32; N] {
        for k in 0..SECTIONS {
            let (turn, was, gave) = (&self.turn[k], &mut self.was[k], &mut self.gave[k]);
            for i in 0..N {
                let y = turn[i] * (x[i] - gave[i]) + was[i];
                (was[i], gave[i]) = (x[i], y);
                x[i] = y;
            }
        }
        x
    }
}

// A sample as a converter of twelve bits has it, whose gain goes up by
// 6 dB, up to three times, as the sound goes down. It knows no top.
#[inline]
fn worded(x: f32) -> f32 {
    const STEP: f32 = 1.0 / 2048.0;
    let fine = match x.abs() {
        a if a >= 0.5 => 1.0,
        a if a >= 0.25 => 0.5,
        a if a >= 0.125 => 0.25,
        _ => 0.125,
    };
    let step = STEP * fine;
    (x / step).round() * step
}

/// How a room is set. Put to `Reverb::set` as often as once a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    /// The room's size, `SIZE.0` to `SIZE.1`: every delay in it is
    /// this many times its length at one.
    pub size: f32,
    /// The seconds to fall 60 dB, by pitch. Five times at
    /// `DECAY_AT` with `[..].into()`, or up to `MOST` points of a
    /// plugin's own with `Decay::at` or `Decay::of`.
    pub decay: Decay,
    /// How far the wandering lines wander, 0 to 1.
    pub wander: f32,
    /// How far off the sound is, 0 to 1. At one there is the room
    /// alone. Nearer, its first echoes are heard by themselves and
    /// what follows is lower, as it is beside whoever is playing.
    pub distance: f32,
    /// Holds what is in the loop for as long as it is set, and lets
    /// nothing more in.
    pub frozen: bool,
    /// What it is made of. The times it rings are those of `decay` in
    /// every one. Changed, the room goes and the new one comes, in a
    /// twentieth of a second.
    pub style: Style,
    /// The plan of the room its first reflections come from, `size`
    /// times as large as at one and with the sound `distance` off. With
    /// none there are the room's own first echoes and no walls.
    pub shape: Option<Shape>,
    /// How loud those are, 1 being as loud against the sound as they
    /// would be there.
    pub walls: f32,
    /// How unlike its two sides are, 0 to 1. At one they have nothing in
    /// common, as in a large room, and at nought it is all in the middle.
    /// It is as loud at each pitch either way. A recording's own first
    /// echoes are as wide as they were.
    pub wide: f32,
    /// How much of that width there is in its lows, 0 to 1: at one as
    /// much as anywhere, and at nought they are in the middle, as two
    /// microphones near each other hear them in any room.
    pub lows: f32,
    /// The pitch those are under, `LOWS_UNDER.0` to `LOWS_UNDER.1` in
    /// hertz: it is half way from the one width to the other there.
    pub lows_under: f32,
    /// How sparse its echoes are, 0 to 1. At nought there are so many
    /// that it is smooth from the start, and at one they can be told
    /// apart for its first tenth or two of a second, which is meant as
    /// lighter, with more air in it. It is as loud and rings as long
    /// either way, and a frozen room stays as it is.
    pub sparse: f32,
    /// How long it takes to come up and hold before it dies away, 0 to
    /// `SWELL_SECS`: half of it to come up and half to hold. At nought it
    /// is there at once. It is as loud all told either way, and falls in
    /// the times asked. Only in a room made `with_swell`.
    pub swell: f32,
}

/// The lowest and the highest a room's lows end, in hertz.
pub const LOWS_UNDER: (f32, f32) = (40.0, 2000.0);

impl Default for Room {
    fn default() -> Self {
        Self {
            size: 1.0,
            decay: Decay::default(),
            wander: 0.5,
            distance: 1.0,
            frozen: false,
            style: Style::Clean,
            shape: None,
            walls: 1.0,
            wide: 1.0,
            lows: 1.0,
            lows_under: 300.0,
            sparse: 0.0,
            swell: 0.0,
        }
    }
}

// How wide the room is, by pitch. Under a corner the sides are turned
// down and the middle up, by filters that turn both alike at every pitch
// (as in `SideCut`): two stages, of which what is over the corner and what
// is under it are taken in different shares. So the room is as loud as it
// was, but for 0.7 dB of it at most round the corner.
#[derive(Debug, Clone)]
struct Breadth {
    now: Wide,
    want: Wide,
    low: [[f64; 2]; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Wide {
    // How much of all of it.
    whole: f32,
    // How much of that there is under the corner, how far a stage goes in
    // a sample, and how much of the two is in the sound.
    lows: f32,
    go: f32,
    is_in: f32,
}

impl Breadth {
    fn new() -> Self {
        let plain = Wide {
            whole: 1.0,
            lows: 1.0,
            go: 0.0,
            is_in: 0.0,
        };
        Self {
            now: plain,
            want: plain,
            low: [[0.0; 2]; 2],
        }
    }

    fn ask(&mut self, room: &Room, rate: f32) {
        let share = |x: f32| {
            if x.is_finite() {
                x.clamp(0.0, 1.0)
            } else {
                1.0
            }
        };
        let under = match room.lows_under.is_finite() {
            true => room.lows_under.clamp(LOWS_UNDER.0, LOWS_UNDER.1),
            false => LOWS_UNDER.0,
        };
        let g = (PI * under as f64 / rate as f64).tan();
        let lows = share(room.lows);
        self.want = Wide {
            whole: share(room.wide),
            lows,
            go: (g / (1.0 + g)) as f32,
            is_in: if lows < 1.0 { 1.0 } else { 0.0 },
        };
        // The corner has nowhere to come from until it is heard.
        if self.now.is_in == 0.0 {
            self.now.go = self.want.go;
        }
    }

    fn reset(&mut self) {
        self.now = self.want;
        self.low = [[0.0; 2]; 2];
    }

    #[inline]
    fn is_on(&self) -> bool {
        self.now.is_in != 0.0 || self.now.whole != 1.0 || self.now != self.want
    }

    #[inline]
    fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        if self.now != self.want {
            let (now, want) = (&mut self.now, self.want);
            now.whole = nearer(now.whole, want.whole);
            now.lows = nearer(now.lows, want.lows);
            now.go = nearer(now.go, want.go);
            now.is_in = nearer(now.is_in, want.is_in);
        }
        let Wide {
            whole,
            lows,
            go,
            is_in,
        } = self.now;
        let (whole, lows, go) = (whole as f64, lows as f64, go as f64);
        let mut halves = [0.5 * (left + right) as f64, 0.5 * (left - right) as f64];
        // What the middle has where the sides have `share`, for the two to
        // come to what they did.
        let middle = |share: f64| (2.0 - share * share).sqrt();
        if is_in > 0.0 {
            let shares = [middle(lows), lows];
            for ((x, low), share) in halves.iter_mut().zip(&mut self.low).zip(shares) {
                let mut stage = |x: f64, kept: usize| {
                    let step = (x - low[kept]) * go;
                    let under = step + low[kept];
                    low[kept] = under + step;
                    under
                };
                let once = stage(*x, 0);
                let twice = stage(once, 1);
                // All that is over the corner, and so much of what is under.
                let narrowed = *x - 2.0 * once + twice - share * twice;
                *x += (narrowed - *x) * is_in as f64;
            }
        } else {
            self.low = [[0.0; 2]; 2];
        }
        let (mid, side) = (halves[0] * middle(whole), halves[1] * whole);
        ((mid + side) as f32, (mid - side) as f32)
    }
}

// Eight delay lines whose lengths can glide and be read between
// samples, kept as one: a sample of each side by side, so a write is
// eight neighbours and not eight places, which is most of what a
// room costs.
#[derive(Debug, Clone)]
//
// Each line lies in one run, since each is read at a place of its own: a
// run is fetched sixteen samples at a time, where with the eight side by
// side every other read fetched anew, and a room reads over fifty places
// a sample.
pub(crate) struct Bank {
    buf: Vec<f32>,
    // From the start of one line to the start of the next.
    apart: usize,
    // How many samples of each line there is room for, less one.
    mask: usize,
    at: usize,
    // How many samples have been written since the bank was last
    // cleared: anything further back reads as nought. Clearing marks
    // it empty instead of emptying it, which for a room's seconds of
    // memory would take longer than a small buffer lasts.
    fresh: usize,
    len: [f32; N],
    want: [f32; N],
    // The lengths as whole numbers, for when they are at rest.
    whole: [usize; N],
    // Whether any length is on its way to where it is wanted.
    moving: bool,
    // The lengths it is fading from, and how much of them there still is;
    // and whether it is to fade again once it is through, to lengths asked
    // for meanwhile.
    leaving: [f32; N],
    left: f32,
    again: bool,
}

// How much further apart the lines of a bank lie than they are long. At
// a power of two apart the same place in every one would want the same
// few places in a processor's cache.
const ASIDE: usize = 80;

impl Bank {
    pub(crate) fn new(longest: usize) -> Self {
        let room = longest.next_power_of_two().max(8);
        Self {
            buf: vec![0.0; (room + ASIDE) * N],
            apart: room + ASIDE,
            mask: room - 1,
            at: 0,
            fresh: 0,
            len: [1.0; N],
            want: [1.0; N],
            whole: [1; N],
            moving: false,
            leaving: [1.0; N],
            left: 0.0,
            again: false,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.fresh = 0;
        self.len = self.want;
        self.whole = self.want.map(|want| want as usize);
        self.moving = false;
        (self.left, self.again) = (0.0, false);
    }

    // Where each line is wanted from here on.
    fn ask(&mut self, want: [f32; N]) {
        self.want = want;
        // It is to fade to these as soon as it is through with the last.
        if self.again {
            return;
        }
        self.moving = self.len != self.want;
        self.whole = self.want.map(|want| want as usize);
    }

    // The same, by a fade from the lengths as they are and not a glide.
    fn fade_to(&mut self, want: [f32; N]) {
        self.want = want;
        if self.left > 0.0 {
            self.again = self.len != want;
            return;
        }
        (self.leaving, self.len, self.moving) = (self.len, want, false);
        self.whole = want.map(|want| want as usize);
        (self.left, self.again) = (1.0, false);
    }

    // What `read_all` gives, with what is left of the lengths it is fading
    // from; `by` is how much of the fade a sample is. Never more than the
    // two are, so a loop it is in cannot gain by it.
    #[cold]
    fn read_faded(&mut self, by: f32) -> [f32; N] {
        let is = self.read_all(0);
        let share = self.left * self.left * (3.0 - 2.0 * self.left);
        let all = std::array::from_fn(|i| {
            let was = self.read(i, self.leaving[i]);
            is[i] + (was - is[i]) * share
        });
        self.left = (self.left - by).max(0.0);
        if self.left == 0.0 && self.again {
            self.fade_to(self.want);
        }
        all
    }

    // The sample of line `i` written `back` writes before the last,
    // or nought if that was before the bank was cleared.
    #[inline]
    pub(crate) fn tap(&self, i: usize, back: usize) -> f32 {
        match back < self.fresh {
            true => self.buf[i * self.apart + ((self.at + self.mask + 1 - back) & self.mask)],
            false => 0.0,
        }
    }

    // What went into line `i` `back` samples ago. On a whole number
    // it is that sample as it was; between two, a curve through four.
    #[inline]
    fn read(&self, i: usize, back: f32) -> f32 {
        let whole = back as usize;
        let part = back - whole as f32;
        if part == 0.0 {
            return self.tap(i, whole);
        }
        // A curve through the sample before `whole` and the three
        // from it on.
        let (y0, y1, y2, y3) = (
            self.tap(i, whole.saturating_sub(1)),
            self.tap(i, whole),
            self.tap(i, whole + 1),
            self.tap(i, whole + 2),
        );
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * part + c2) * part + c1) * part + y1
    }

    // Every length a step nearer to where it is wanted; once one is
    // there it is exactly there, and its reads are whole again. With
    // none on its way there is nothing to do, which is nearly always.
    #[inline]
    fn glide(&mut self) {
        if !self.moving || self.again {
            return;
        }
        let mut moving = false;
        for (len, want) in self.len.iter_mut().zip(self.want) {
            let gap = want - *len;
            // Never by less than a line this long can be told apart from
            // itself, or the last half of a sample is never gone.
            let step = (gap * GLIDE).abs().max(SLOWEST);
            *len = match gap.abs() <= step.max(0.01) {
                true => want,
                false => *len + step.copysign(gap),
            };
            moving |= *len != want;
        }
        self.moving = moving;
    }

    // What went into every line its own length ago, less `less`
    // samples. With the lengths at rest and the bank full, which is
    // nearly always, that is eight plain loads.
    #[inline]
    fn read_all(&self, less: usize) -> [f32; N] {
        if self.moving || self.fresh <= self.mask {
            return std::array::from_fn(|i| self.read(i, self.len[i] - less as f32));
        }
        let from = self.at + self.mask + 1 + less;
        std::array::from_fn(|i| self.buf[i * self.apart + ((from - self.whole[i]) & self.mask)])
    }

    #[inline]
    pub(crate) fn write(&mut self, x: &[f32; N]) {
        self.at = (self.at + 1) & self.mask;
        for (line, x) in self.buf.chunks_exact_mut(self.apart).zip(x) {
            line[self.at] = *x;
        }
        self.fresh = (self.fresh + 1).min(self.mask + 1);
    }
}

// The loss of one line: a gain and a filter for every point, a shelf
// at each end and a bell at each between. Second order, memory in
// doubles.
const FILTERS: usize = MOST;
// A shelf in the middle is two filters turned as one: a step up where it
// begins and the same step down where it ends.
const HALVES: usize = 2 * FILTERS;
// What is solved for: every filter's gain and, last, the line's own.
const KNOBS: usize = FILTERS + 1;
// The pitches a line's loss is fitted at: the points themselves and
// three between each two, where it is held to the straight line from
// one to the other. Before them the two ends of all pitch, which are
// fitted to nothing and only looked at, since a shelf goes on past its
// point; and where the line levels off past each end (`LEVELS`).
const BETWEEN: usize = 4;
const ENDS: usize = 2;
const LEVELLED: usize = 2;
const ROWS: usize = ENDS + LEVELLED + (MOST - 1) * BETWEEN + 1;
// How much more being right at a point counts than between two. As it
// is, the points are met within two in a hundred and the stretches
// between within five.
const AT_A_POINT: f64 = 4.0;
// The least a line that is met may lose, against the least it was asked
// to at a point: half, so that nothing there is to hear rings for more than
// twice the longest time asked. Past the last point a gentle shelf goes on
// the way it was going, and is held to that as far as a tail is heard, in
// Hz. Beyond that it is only kept from ringing for ever.
const LEAST: f64 = 0.5;
const LEAST_PAST: f64 = 0.25;
const HEARD: (f64, f64) = (LOWEST_HZ, 16_000.0);
// Keeps the gains small where two sets of them would do as well: one
// more is solved for than there are points.
const SMALL: f64 = 1e-5;
// How many times a line's gains are tried and put right.
const TRIES: usize = 6;
// How near what the filters give is to be to what they were taken to
// give, before the trying stops, as a share of the fall asked.
const NEAR: f64 = 0.004;
// How far off a line is, all in all, when it is taken as one that
// cannot be met, where an ordinary room's is a hundredth; and how much
// further such a line is turned down than what was seen of it asks
// for, as a share of the most it was to lose.
const UNMET: f64 = 0.5;
const OVER: f64 = 0.01;
// The lowest a pitch is put, and the highest as a share of the rate.
const LOWEST_HZ: f64 = 20.0;
// The most any one filter of a line is asked to cut or lift, in dB.
// A room that wants more (a tenth of a second beside thirty, in the
// largest room) is not met there, and it was never going to be: but a
// filter lifting two hundred dB, set while the line is full of sound,
// turns what it remembers into something that is not a number.
const MOST_DB: f64 = 60.0;
// How close two points may be unless they are let nearer: a third of an
// octave, 2^(1/3).
const APART: f64 = 1.259_921_049_894_873_2;
// Which of the diffuser's steps the first echoes are heard after: by
// the third there are 512 of them in the first 40 ms, unlike on the
// two sides and still apart. How loud they are at the nearest, and
// the room after them; and how much of the way a moved distance goes
// in one sample.
const ECHOES_AFTER: usize = 2;
const NEAR_ECHOES: f32 = 1.4;
const NEAR_ROOM: f32 = 0.2;
const NEAR_EASE: f32 = 0.001;
// And what the step that scatters keeps: quicker, as what the lines lose
// is, or a room asked for a long fall would swell before it had it.
const KEPT_EASE: f32 = 0.005;
// How much of what it loses a line may be given back.
const GIVEN_BACK: f32 = 0.8;

// The middle one of the times a room rings for.
fn middle_of(decay: &Decay) -> f32 {
    let points = decay.points();
    let secs = points.iter().map(|point| point.secs.max(0.05).ln());
    (secs.sum::<f32>() / points.len() as f32).exp()
}

// A level a step nearer to where it is going, and there once a step is
// less than it can be told apart by.
fn nearer(now: f32, want: f32) -> f32 {
    nearer_by(now, want, NEAR_EASE)
}

pub(crate) fn nearer_by(now: f32, want: f32, ease: f32) -> f32 {
    let next = now + (want - now) * ease;
    match next == now || (want - next).abs() < 1e-5 {
        true => want,
        false => next,
    }
}
/// The loudest a room's walls are put, against what they would be.
pub const MOST_WALLS: f32 = 4.0;
// How far a bell reaches, against the ways to its two neighbours taken
// together (their geometric mean: half the way between them where they
// are as far off as each other), when it is given no width of its own; how far in toward
// the next point a shelf's corner is, as a share of the way; and how
// gentle a shelf is (one is as gentle as two real poles). The three
// were looked for together, over rooms that slope, go up and down
// and stand up in the middle, for the least stray from a straight
// line between points two octaves, one, a half and a third apart.
const REACH: f64 = 1.25;
// In a gap wider than this, in octaves, stands one more bell, halfway:
// two that far apart cannot draw a straight line between them once
// their other neighbours are near.
const WIDE_GAP: f64 = 2.1;
// An end whose neighbour is nearer than this, in octaves, has its shelf
// this far past it and a bell where it stands: a shelf turns over about
// two octaves, and one between two points so near would go on climbing
// a long way past the last. So has one with a narrow point past it.
const LEVELS: f64 = 1.2;
// How a room with narrow points is fitted. `ways` is the widest such a
// point is taken as, in ways to the nearest point: two that stand
// together, each reaching past the other, could not both be met. `end`
// is how much an end of all pitch counts when the last point before it
// is narrow: past that one nothing else says where the line goes, and
// it could go on to gain. `level` is whether the line is held level past
// its two ends (`levelled`), and `off` whether what stands out of the line
// stands off it by itself (`stood_off`).
#[derive(Debug, Clone, Copy)]
struct Hold {
    ways: f64,
    end: f64,
    level: bool,
    off: bool,
}
// The first is how a room is fitted. One that cannot be met so (a line
// would have to be turned down, and ring shorter than was asked) is
// tried again with its points reaching less far, and then with its ends
// held level: a steep line's shelves go on past its ends, and it would
// have to be turned down at every pitch for what they come to there. Last
// it is tried with no part of it drawn that its filters need not draw: a
// point between two that are both longer, or both shorter, as a bell off
// the line from the one to the other, and a shelf as a bell.
const HOLDS: [Hold; 10] = [
    Hold {
        ways: 1.6,
        end: 1.0,
        level: false,
        off: false,
    },
    Hold {
        ways: 1.0,
        end: 1.0,
        level: false,
        off: false,
    },
    Hold {
        ways: 0.6,
        end: 1.0,
        level: false,
        off: false,
    },
    Hold {
        ways: 0.6,
        end: 4.0,
        level: false,
        off: false,
    },
    Hold {
        ways: 1.6,
        end: 1.0,
        level: true,
        off: false,
    },
    Hold {
        ways: 0.6,
        end: 1.0,
        level: true,
        off: false,
    },
    Hold {
        ways: 1.6,
        end: 1.0,
        level: false,
        off: true,
    },
    Hold {
        ways: 0.6,
        end: 1.0,
        level: false,
        off: true,
    },
    Hold {
        ways: 1.6,
        end: 1.0,
        level: true,
        off: true,
    },
    Hold {
        ways: 0.6,
        end: 1.0,
        level: true,
        off: true,
    },
];
// A room no way can meet goes from one point to the next more steeply than
// its filters can, and a line turned down for that would ring short at all
// the other pitches too. So its ways are made less steep, by leaving the
// longer of two points where it is and bringing the shorter up, until it
// can be met: as steep as that allows, looked for by halves among steps of
// so much. The least steep is so many times an octave what the line loses
// at its longest, which for a long tail in a small room is next to nothing.
const STEEP_LEAST: f64 = 0.7;
const STEEP_STEP: f64 = 1.05;
const BACK: usize = 2;

// Where that looking is: the last step that was met, the first that was
// not, and the one being tried. It is looked for on the one line that is
// hardest to meet, and only what it comes to is tried on them `all`: if
// one of those cannot be met either, `BACK` steps less steep.
#[derive(Debug, Clone, Copy)]
struct Easing {
    met: usize,
    not: usize,
    tried: usize,
    all: bool,
}
// The ways of holding a room that are passed over in that looking: each is
// between two others, and one that they miss is met a step or so on.
const SKIPPED: [usize; 2] = [1, 3];
const CORNER: f64 = 0.48;
const GENTLE: f64 = 0.9;
// The steps of a shelf in the middle: steep enough for the room to be a
// tenth from what it was half an octave past them, and no steeper, since
// beside a steeper one it rings for more than it was asked to.
const STEP: f64 = 0.54;
// The most dB a shelf in the middle stands off for each octave of its
// width. Its steps go no faster than 12 dB an octave, so one deeper than
// this for how wide it is would not be level, nor get there: it is a bell.
const STEEPEST: f64 = 8.0;
// How much of the line's own loss a notch still adds or takes at the edge
// of its width: the room there rings for three quarters of what it would,
// or for a third longer.
const EDGE: (f64, f64) = (0.33, 0.25);
const HIGHEST_OF_RATE: f64 = 0.4;

// How far past its ends a line is held level, as a ratio. Looked for over
// rooms drawn by chance: nearer leaves more of the climb past it, and
// further is no better.
const PAST: f64 = 3.0;

// A decay with a point more past each of its ends, as long as the line is
// there, and what each line is to lose at every point of it. As it was
// where there is no room for either, and where every point is narrow,
// which has no line to speak of.
fn levelled(decay: &Decay, wants: &[[f64; MOST]; N], rate: f32) -> (Decay, [[f64; MOST]; N]) {
    let hz = placed(decay, rate);
    let count = decay.count;
    let (lowest, highest) = (hz[0], hz[count - 1]);
    let on = |k: &usize| decay.points[*k].own_width().is_none();
    let (Some(first), Some(last)) = ((0..count).find(on), (0..count).rfind(on)) else {
        return (*decay, *wants);
    };
    let under = (lowest / PAST).max(LOWEST_HZ);
    let over = (highest * PAST).min(rate as f64 * HIGHEST_OF_RATE);
    // Highest first, so that the places of those under it stay.
    let more = [
        (count, last, over, over / highest),
        (0, first, under, lowest / under),
    ];
    let (mut decay, mut wants) = (*decay, *wants);
    for (k, like, hz, way) in more {
        if way < APART || decay.count == MOST {
            continue;
        }
        let point = Point::at(hz as f32, decay.points[like].secs);
        decay.points[k..].rotate_right(1);
        decay.points[k] = point;
        for want in &mut wants {
            let lost = want[like];
            want[k..].rotate_right(1);
            want[k] = lost;
        }
        decay.count += 1;
    }
    (decay, wants)
}

// How near one of its neighbours is, in octaves, to a point that is taken
// off the line for standing out of it. Further from both it has the room to
// be met on the line, or to be eased, and off it a deep one would have the
// pitches beside it ring for half as long again as they do.
const CROWDED: f64 = 1.5;

// A decay with no more on its line than goes one way: a point that is longer
// than both its neighbours, or shorter than both, is given a width of its
// own, half the way from the one to the other, and so is a bell off the line
// between them; and a shelf is a bell. None where that leaves it as it was.
fn stood_off(decay: &Decay, lost: &[f64; MOST], rate: f32) -> Option<Decay> {
    let hz = placed(decay, rate);
    let mut out = *decay;
    for k in 0..decay.count {
        let point = &mut out.points[k];
        if point.stands == Stands::Shelf {
            point.wide = point.own_width().unwrap_or(0.0) as f32;
            point.stands = Stands::Bell;
        }
        if k == 0 || k + 1 == decay.count || point.own_width().is_some() {
            continue;
        }
        let (under, over) = (lost[k] - lost[k - 1], lost[k] - lost[k + 1]);
        let near = (hz[k] / hz[k - 1]).min(hz[k + 1] / hz[k]).log2();
        if under * over > 0.0 && near < CROWDED {
            point.wide = (0.5 * (hz[k + 1] / hz[k - 1]).log2()) as f32;
        }
    }
    (out != *decay).then_some(out)
}

// A decay's pitches, put where they can be met: each a number, as far
// over the one before as this decay has them or further, the lowest at
// `LOWEST_HZ` or over and the highest under what the rate can carry.
// Each is given room for those over it, so they always fit.
fn placed(decay: &Decay, rate: f32) -> [f64; MOST] {
    let top = rate as f64 * HIGHEST_OF_RATE;
    let mut hz = [0.0; MOST];
    for (k, point) in decay.points().iter().enumerate() {
        let asked = match point.hz.is_finite() {
            true => point.hz as f64,
            false => LOWEST_HZ,
        };
        let floor = match k {
            0 => LOWEST_HZ,
            _ => hz[k - 1] * decay.apart,
        };
        let over = (decay.count - 1 - k) as i32;
        // At a rate too low to hold them all, or by a hair of
        // rounding, the room left over can come out under the floor:
        // the floor wins, and `clamp` is never asked for the
        // impossible, which it answers by stopping the plugin.
        let ceiling = (top / decay.apart.powi(over)).max(floor);
        hz[k] = asked.clamp(floor, ceiling);
    }
    hz
}

// What a point's filter is, from where it stands and what it was
// asked to be.
#[derive(Debug, Clone, Copy)]
enum Filter {
    Low { turn: f64 },
    High { turn: f64 },
    Bell { turn: f64, sharp: f64 },
    // `sharp` is what a bell of that width would have, and `rest` how much
    // of it is left at the edge.
    Notch { turn: f64, sharp: f64, rest: f64 },
    // From one turn to another.
    Band { from: f64, to: f64 },
}

impl Filter {
    fn made(self, db: f64) -> [f64; 5] {
        let db = db.clamp(-MOST_DB, MOST_DB);
        let ratio = 10f64.powf(db / 20.0);
        match self {
            Self::Low { turn } => shelf(ratio, turn, false, GENTLE),
            Self::High { turn } => shelf(ratio, turn, true, GENTLE),
            Self::Bell { turn, sharp } => bell(ratio, turn, sharp),
            Self::Notch { turn, sharp, rest } => bell(ratio, turn, sharp * drawn_in(db, rest)),
            Self::Band { from, .. } => shelf(ratio, from, true, STEP),
        }
    }

    // The other half of one that is two.
    fn more(self, db: f64) -> Option<[f64; 5]> {
        let Self::Band { to, .. } = self else {
            return None;
        };
        let ratio = 10f64.powf(-db.clamp(-MOST_DB, MOST_DB) / 20.0);
        Some(shelf(ratio, to, true, STEP))
    }
}

// What a filter gives, both halves of it, where `filter_db` has `phi`.
fn gives((first, more): &([f64; 5], Option<[f64; 5]>), phi: f64) -> f64 {
    let more = more.as_ref().map_or(0.0, |more| filter_db(more, phi));
    filter_db(first, phi) + more
}

// How much sharper a bell of `db` is to be than its width says, for only
// `rest` of it to be left at the edge of that. A bell's skirts reach further
// the taller it is, so a tall one is drawn in further.
fn drawn_in(db: f64, rest: f64) -> f64 {
    let tall = db.abs().max(0.01);
    let least = 10f64.powf(-tall / 20.0);
    let edge = 10f64.powf(-rest * tall / 10.0);
    ((edge / least - least) / (1.0 - edge)).sqrt()
}

// Where a filter stands, as `filter_db` has it: the middle of a bell, and
// near the corner of a shelf.
fn middle(c: &[f64; 5]) -> f64 {
    let cos = -c[3] / (1.0 + c[4]);
    0.5 * (1.0 - cos.clamp(-1.0, 1.0))
}

// Whether two filters are further than that apart there.
const PARTED_DB: f64 = 12.0;
fn parted(a: &[f64; 5], b: &[f64; 5], phi: f64) -> bool {
    (filter_db(a, phi) - filter_db(b, phi)).abs() > PARTED_DB
}

// What a filter remembers, in terms that mean the same whatever its numbers
// are: how far the two integrators of the same filter, made as a state
// variable one, are charged. `out` is that from what `step` keeps, and
// `back` is what `step` is to keep for it. Nought where a filter does
// nothing, which says nothing of what went through it.
struct Charge {
    // What each integrator gives of this sample and the next with nothing
    // more coming in.
    now: [f64; 2],
    then: [f64; 2],
    a1: f64,
}

impl Charge {
    fn of(c: &[f64; 5]) -> Self {
        let [b0, b1, b2, a1, a2] = *c;
        let (dc, top) = (1.0 + a1 + a2, 1.0 - a1 + a2);
        // The turn and the damping, and how much of what comes in, of the
        // band and of the low goes out.
        let g = (dc / top).max(0.0).sqrt();
        let d = 4.0 / top;
        let high = (b0 - b1 + b2) / top;
        let low = (b0 + b1 + b2) / dc - high;
        let band = (b0 - high - low * g * g / d) * d / g;
        // One step of the two with nothing coming in.
        let (v1, v2) = ([1.0 / d, -g / d], [g / d, 1.0 - g * g / d]);
        let now = [band * v1[0] + low * v2[0], band * v1[1] + low * v2[1]];
        let next = [
            [2.0 * v1[0] - 1.0, 2.0 * v1[1]],
            [2.0 * v2[0], 2.0 * v2[1] - 1.0],
        ];
        let then = [0, 1].map(|k| now[0] * next[0][k] + now[1] * next[1][k]);
        Self { now, then, a1 }
    }

    fn out(&self, z: [f64; 2]) -> [f64; 2] {
        let (now, then) = (z[0], z[1] - self.a1 * z[0]);
        let over = self.now[0] * self.then[1] - self.now[1] * self.then[0];
        let out = [
            (now * self.then[1] - then * self.now[1]) / over,
            (then * self.now[0] - now * self.then[0]) / over,
        ];
        match out.iter().all(|x| x.is_finite()) {
            true => out,
            false => [0.0; 2],
        }
    }

    fn back(&self, charge: [f64; 2]) -> [f64; 2] {
        let of = |row: &[f64; 2]| row[0] * charge[0] + row[1] * charge[1];
        let now = of(&self.now);
        let z = [now, of(&self.then) + self.a1 * now];
        match z.iter().all(|x| x.is_finite()) {
            true => z,
            false => [0.0; 2],
        }
    }
}

// A pitch the loss is fitted at: how much of what each point asks it is
// to have, and how much it counts.
#[derive(Debug, Clone, Copy, Default)]
struct Row {
    of: [f64; MOST],
    counts: f64,
    // The square of the sine of half its angle: what a filter's gain
    // there is worked out from.
    phi: f64,
}

// Where a room's points are, as its filters need them.
#[derive(Debug, Clone, Copy)]
struct Places {
    count: usize,
    // How many filters there are: one for each point, and those that
    // stand in the wide gaps.
    used: usize,
    filters: [Filter; FILTERS],
    // Which of them are two, in the order their other halves come after
    // all the first ones.
    twos: [usize; FILTERS],
    two: usize,
    rows: [Row; ROWS],
    // The lowest and the highest pitch a tail is heard at (`HEARD`), as
    // `Loss::db_of` has them.
    heard: [f64; 2],
}

impl Places {
    // `middle` is what the middle line is to lose at each point.
    fn new(decay: &Decay, rate: f32, hold: &Hold, middle: &[f64; MOST]) -> Self {
        let hz = placed(decay, rate);
        let count = decay.count;
        let turn = |hz: f64| 2.0 * PI * hz / rate as f64;
        let phi = |hz: f64| (turn(hz) * 0.5).sin().powi(2);
        let toward = |from: f64, to: f64| turn(from * (to / from).powf(CORNER)).min(2.6);
        // The points with a width of their own stand off the line that
        // the others make. If all have one, the middle one is the line.
        let wide = |k: usize| decay.points[k].own_width().is_some();
        let all = (0..count).all(wide);
        let narrow = |k: usize| wide(k) && !(all && k == count / 2);
        let mut line = [0; MOST];
        let mut n = 0;
        for k in (0..count).filter(|k| !narrow(*k)) {
            line[n] = k;
            n += 1;
        }
        let line = &line[..n];
        let last = n - 1;
        let on = |k: usize| hz[line[k]];
        let octaves = |k: usize| (on(k + 1) / on(k)).log2();

        // Where the line's filters stand: at its points, in the middle
        // of its wide gaps, and past an end whose neighbour is near.
        let mut stand = [0.0; FILTERS];
        let mut used = 0;
        let mut spare = FILTERS - count;
        let past = 2f64.powf(LEVELS);
        let mut levels = |near: usize, end: usize, to: f64| {
            let close = last > 0 && (octaves(near) < LEVELS || narrow(end)) && spare > 0;
            let there = (0.5 * LOWEST_HZ..rate as f64 * 0.45).contains(&to);
            (close && there).then(|| {
                spare -= 1;
                to
            })
        };
        let below = levels(0, 0, on(0) / past);
        let above = levels(last.saturating_sub(1), count - 1, on(last) * past);
        let mut put = |hz: f64| {
            stand[used] = hz;
            used += 1;
        };
        below.into_iter().for_each(&mut put);
        for k in 0..n {
            put(on(k));
            if k < last && octaves(k) > WIDE_GAP && spare > 0 {
                spare -= 1;
                put((on(k) * on(k + 1)).sqrt());
            }
        }
        above.into_iter().for_each(&mut put);

        let bell = |hz: f64, octaves: f64| {
            let wide = 2f64.powf(octaves);
            Filter::Bell {
                turn: turn(hz),
                sharp: wide.sqrt() / (wide - 1.0),
            }
        };
        let end = used - 1;
        let mut filters = [Filter::High { turn: 1.0 }; FILTERS];
        for (k, filter) in filters.iter_mut().enumerate().take(used) {
            let at = stand[k];
            // The two ends reach on as shelves, and a bell is as wide
            // as the ways to its neighbours make it (`REACH`).
            *filter = match k {
                0 => Filter::Low {
                    turn: toward(at, stand[1.min(end)]),
                },
                k if k == end => Filter::High {
                    turn: toward(at, stand[end - 1]),
                },
                _ => {
                    let (under, over) = (at / stand[k - 1], stand[k + 1] / at);
                    bell(at, (under.log2() * over.log2()).sqrt() * REACH)
                }
            };
        }
        // No wider than reaches a little past the nearest point, or two
        // that stand together could not both be met.
        let own = |k: usize| {
            let way = |to: usize| (hz[k] / hz[to]).log2().abs() * hold.ways;
            let under = if k > 0 { way(k - 1) } else { f64::MAX };
            let over = if k + 1 < count { way(k + 1) } else { f64::MAX };
            let own = decay.points[k].own_width().unwrap_or(0.0);
            own.min(under.min(over))
        };
        // The line at a pitch, as a share of each of its points.
        let along = |at: f64| -> [f64; MOST] {
            let mut of = [0.0; MOST];
            match (0..n).find(|k| on(*k) > at) {
                Some(0) => of[line[0]] = 1.0,
                None => of[line[last]] = 1.0,
                Some(k) => {
                    let share = (at / on(k - 1)).log2() / octaves(k - 1);
                    of[line[k - 1]] = 1.0 - share;
                    of[line[k]] = share;
                }
            }
            of
        };
        // How far each narrow one stands off it, in dB, and the filter
        // that takes it there.
        let (mut twos, mut two) = ([0; FILTERS], 0);
        let mut offs = [None; MOST];
        for k in (0..count).filter(|k| narrow(*k)) {
            let there: f64 = along(hz[k])
                .iter()
                .zip(middle)
                .map(|(of, db)| of * db)
                .sum();
            let off = middle[k] - there;
            let half = 2f64.powf(0.5 * own(k));
            let edge = if off < 0.0 { EDGE.0 } else { EDGE.1 };
            filters[used] = match (decay.points[k].stands, bell(hz[k], own(k))) {
                (Stands::Notch, Filter::Bell { turn, sharp }) => Filter::Notch {
                    turn,
                    sharp,
                    rest: (edge * there / off).abs().clamp(0.001, 0.5),
                },
                (Stands::Shelf, _) if off.abs() < STEEPEST * own(k) => Filter::Band {
                    from: turn(hz[k] / half),
                    to: turn(hz[k] * half).min(2.9),
                },
                (_, bell) => bell,
            };
            if matches!(filters[used], Filter::Band { .. }) {
                (twos[two], two) = (used, two + 1);
            }
            if !matches!(filters[used], Filter::Bell { .. }) {
                let off = if off.abs() < 0.01 { -0.01 } else { off };
                let halves = (filters[used].made(off), filters[used].more(off));
                offs[k] = Some((halves, gives(&halves, phi(hz[k]))));
            }
            used += 1;
        }

        // The line, and with it how much of each narrow one is there.
        let shape = |at: f64| -> [f64; MOST] {
            let mut of = along(at);
            for k in (0..count).filter(|k| narrow(*k)) {
                if let Some((halves, most)) = &offs[k] {
                    of[k] = gives(halves, phi(at)) / most;
                    continue;
                }
                let span = 2f64.powf(own(k));
                let off = (at / hz[k] - hz[k] / at) * span.sqrt() / (span - 1.0);
                of[k] = 1.0 / (1.0 + off * off);
            }
            of
        };
        // A bell reaches the points beside it, so how high the line and
        // each bell stand is solved for, for every point to be met.
        let back = match n == count {
            true => None,
            false => Some(turned_back(&std::array::from_fn(|k| shape(hz[k])), count)),
        };
        let wanted = |at: f64| -> [f64; MOST] {
            let of = shape(at);
            match &back {
                None => of,
                Some(back) => std::array::from_fn(|k| (0..count).map(|j| of[j] * back[j][k]).sum()),
            }
        };
        let rows = std::array::from_fn(|r| {
            let row = |at: f64, counts: f64| Row {
                of: wanted(at),
                counts,
                phi: phi(at),
            };
            match r.checked_sub(ENDS) {
                None => Row {
                    of: wanted([LOWEST_HZ * 0.1, rate as f64][r]),
                    phi: r as f64,
                    counts: if narrow([0, count - 1][r]) {
                        hold.end
                    } else {
                        0.0
                    },
                },
                Some(0) => row(below.unwrap_or(hz[0]), below.map_or(0.0, |_| AT_A_POINT)),
                Some(1) => row(
                    above.unwrap_or(hz[count - 1]),
                    above.map_or(0.0, |_| AT_A_POINT),
                ),
                Some(r) => {
                    let (under, step) = ((r - LEVELLED) / BETWEEN, (r - LEVELLED) % BETWEEN);
                    if under >= count || (under == count - 1 && step > 0) {
                        return Row::default();
                    }
                    let next = (under + 1).min(count - 1);
                    let on = step as f64 / BETWEEN as f64;
                    row(
                        hz[under] * (hz[next] / hz[under]).powf(on),
                        if step == 0 { AT_A_POINT } else { 1.0 },
                    )
                }
            }
        });
        Self {
            count,
            used,
            filters,
            twos,
            two,
            rows,
            heard: [HEARD.0, HEARD.1.min(rate as f64 * HIGHEST_OF_RATE)].map(turn),
        }
    }

    fn rows(&self) -> &[Row] {
        &self.rows[..ENDS + LEVELLED + (self.count - 1) * BETWEEN + 1]
    }

    // What a line is to lose at each row, from what it is to lose at
    // each point. Between two narrow points, or past one, it may be
    // less than any of them asks, but never less than half that.
    fn wants(&self, at_points: &[f64; MOST]) -> [f64; ROWS] {
        let asked = &at_points[..self.count];
        let least = asked.iter().fold(f64::MIN, |a, b| a.max(*b));
        let mut out = [0.0; ROWS];
        for (out, row) in out.iter_mut().zip(self.rows()) {
            let of: f64 = row.of.iter().zip(asked).map(|(of, want)| of * want).sum();
            *out = of.min(least * 0.5);
        }
        out
    }
}

// A square of `n` numbers a side turned over: what undoes it. It is
// near enough one down its middle for that to be safe.
fn turned_back(of: &[[f64; MOST]; MOST], n: usize) -> [[f64; MOST]; MOST] {
    let mut m = *of;
    let mut out = [[0.0; MOST]; MOST];
    (0..n).for_each(|k| out[k][k] = 1.0);
    for col in 0..n {
        let by = 1.0 / m[col][col];
        m[col]
            .iter_mut()
            .chain(&mut out[col])
            .for_each(|x| *x *= by);
        let (lead, lead_out) = (m[col], out[col]);
        for row in (0..n).filter(|row| *row != col) {
            let by = m[row][col];
            for k in 0..n {
                m[row][k] -= by * lead[k];
                out[row][k] -= by * lead_out[k];
            }
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Loss {
    // What it loses at every pitch alike, of what once round does, and the
    // same less what the step that scatters loses of that.
    gain: f64,
    lifted: f64,
    // The least it loses at any pitch it was looked at, in dB.
    gives: f64,
    // And how much of that it loses at the worst of many more, as a share:
    // gone over on one line, since what the rest lose is that in
    // proportion.
    closely: f64,
    used: usize,
    // How many of those are the other halves of shelves, after the rest.
    two: usize,
    z: [[f64; 2]; HALVES],
    filters: [[f64; 5]; HALVES],
}

impl Default for Loss {
    fn default() -> Self {
        Self {
            gain: 1.0,
            lifted: 1.0,
            gives: 0.0,
            closely: 1.0,
            used: 0,
            two: 0,
            filters: [[1.0, 0.0, 0.0, 0.0, 0.0]; HALVES],
            z: [[0.0; 2]; HALVES],
        }
    }
}

// A shelf of `gain` (as a ratio) below or above `turn` (the corner as
// a share of the rate, times two pi), as gentle as `gentle`.
fn shelf(gain: f64, turn: f64, high: bool, gentle: f64) -> [f64; 5] {
    let a = gain.sqrt();
    let (sin, cos) = turn.sin_cos();
    let root = 2.0 * a.sqrt() * sin * gentle;
    // The low shelf's numbers; the high shelf's are the same with
    // the sign of every cosine turned.
    let c = if high { -cos } else { cos };
    let b0 = a * ((a + 1.0) - (a - 1.0) * c + root);
    let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * c);
    let b2 = a * ((a + 1.0) - (a - 1.0) * c - root);
    let a0 = (a + 1.0) + (a - 1.0) * c + root;
    let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * c);
    let a2 = (a + 1.0) + (a - 1.0) * c - root;
    let odd = if high { -1.0 } else { 1.0 };
    [b0 / a0, odd * b1 / a0, b2 / a0, odd * a1 / a0, a2 / a0]
}

// A bell of `gain` at `turn`, as sharp as `sharp` (its pitch over its
// width).
fn bell(gain: f64, turn: f64, sharp: f64) -> [f64; 5] {
    let a = gain.sqrt();
    let (sin, cos) = turn.sin_cos();
    let alpha = sin / (2.0 * sharp);
    let a0 = 1.0 + alpha / a;
    [
        (1.0 + alpha * a) / a0,
        -2.0 * cos / a0,
        (1.0 - alpha * a) / a0,
        -2.0 * cos / a0,
        (1.0 - alpha / a) / a0,
    ]
}

// How many dB a filter gives where the square of the sine of half the
// angle is `phi`: a form that keeps its figures at the lowest pitches,
// and asks for no sine.
fn filter_db(c: &[f64; 5], phi: f64) -> f64 {
    10.0 * filter_power(c, phi).log10()
}

// The same as a power.
fn filter_power(c: &[f64; 5], phi: f64) -> f64 {
    let power = |a: f64, b: f64, c: f64| {
        let sum = a + b + c;
        sum * sum - 4.0 * phi * (a * b + 4.0 * a * c + b * c) + 16.0 * phi * phi * a * c
    };
    power(c[0], c[1], c[2]) / power(1.0, c[3], c[4])
}

// The same of many filters at one pitch after another: what does not go by
// the pitch is worked out once, and the filters stand side by side. To the
// bit what `filter_db` says.
struct Given {
    over: [[f64; FILTERS]; 4],
    under: [[f64; FILTERS]; 4],
}

impl Given {
    fn by(filters: &[[f64; 5]]) -> Self {
        let kept = |of: &dyn Fn(&[f64; 5]) -> [f64; 3]| {
            let mut out = [[0.0; FILTERS]; 4];
            for (k, filter) in filters.iter().enumerate() {
                let [a, b, c] = of(filter);
                let sum = a + b + c;
                out[0][k] = sum * sum;
                out[1][k] = a * b + 4.0 * a * c + b * c;
                (out[2][k], out[3][k]) = (a, c);
            }
            out
        };
        Self {
            over: kept(&|c| [c[0], c[1], c[2]]),
            under: kept(&|c| [1.0, c[3], c[4]]),
        }
    }

    fn at(&self, phi: f64, used: usize) -> [f64; FILTERS] {
        let (once, twice) = (4.0 * phi, 16.0 * phi * phi);
        let power = |[sum, mixed, a, c]: &[[f64; FILTERS]; 4]| -> [f64; FILTERS] {
            std::array::from_fn(|k| sum[k] - once * mixed[k] + twice * a[k] * c[k])
        };
        let (over, under) = (power(&self.over), power(&self.under));
        let mut db: [f64; FILTERS] = std::array::from_fn(|k| over[k] / under[k]);
        db[..used].iter_mut().for_each(|db| *db = 10.0 * db.log10());
        db
    }
}

// What each filter gives at each row for each dB asked of it. The
// line's own gain is the same at every pitch and is not kept here.
type Shares = [[f64; FILTERS]; ROWS];

fn shares(at: &Places) -> Shares {
    let mut out = [[0.0; FILTERS]; ROWS];
    for (k, filter) in at.filters[..at.used].iter().enumerate() {
        let (made, more) = (filter.made(-1.0), filter.more(-1.0));
        for (row, out) in at.rows().iter().zip(&mut out) {
            let more = more.map_or(0.0, |more| filter_db(&more, row.phi));
            out[k] = -filter_db(&made, row.phi) - more;
        }
    }
    out
}

// The gains that, through `shares`, come nearest to `want` at every
// row at once, as shares of what is wanted there: least squares, by
// elimination. The last is the line's own.
fn solve(shares: &Shares, wants: &[f64; ROWS], at: &Places) -> [f64; KNOBS] {
    let n = at.used;
    let knobs = n + 1;
    let mut m = [[0.0f64; KNOBS + 1]; KNOBS];
    // Whole lines, two rows at a time: more sums than are needed, and fewer
    // than a processor does one by one. Half the working out of a room with
    // ten points went here.
    let counted = at.rows().iter().zip(shares).zip(wants);
    let mut lines =
        counted
            .filter(|((row, _), _)| row.counts != 0.0)
            .map(|((row, share), wanted)| {
                let per = row.counts / wanted;
                let mut line = [0.0; KNOBS + 1];
                (0..n).for_each(|k| line[k] = share[k] * per);
                line[n] = per;
                line[KNOBS] = row.counts;
                line
            });
    while let Some(one) = lines.next() {
        let two = lines.next().unwrap_or([0.0; KNOBS + 1]);
        for (i, m) in m.iter_mut().enumerate() {
            let by = (one[i], two[i]);
            for j in 0..=KNOBS {
                m[j] = m[j] + by.0 * one[j] + by.1 * two[j];
            }
        }
    }
    let small = SMALL * m[n][n];
    (0..n).for_each(|i| m[i][i] += small);
    for col in 0..knobs {
        let row = m[col];
        for under in m.iter_mut().take(knobs).skip(col + 1) {
            let by = under[col] / row[col];
            for j in 0..=KNOBS {
                under[j] -= by * row[j];
            }
        }
    }
    let mut out = [0.0; KNOBS];
    for k in (0..knobs).rev() {
        let known: f64 = (k + 1..knobs).map(|j| m[k][j] * out[j]).sum();
        out[k] = (m[k][KNOBS] - known) / m[k][k];
    }
    // The line's own gain is kept at the end whatever the count.
    out.swap(n, KNOBS - 1);
    out
}

// How a try came out.
struct Tried {
    // How far what the filters give is from what they were taken to
    // give, at the worst, as a share of what is wanted.
    astray: f64,
    // How far it is from what is wanted, all in all.
    off: f64,
    // The least the line loses at any pitch from the first point to
    // the last, and at any past them.
    least: f64,
    past: f64,
}

// A line's gains on their way to what is wanted. `first` is the gains to
// begin from, and `known` what the filters were found to give at gains
// about like them: a filter's reach into its neighbours is not in
// proportion to its gain once the gain is large, as a long line's is, so
// each try measures what they really give and solves again with that.
struct Going {
    want: [f64; MOST],
    // And at every row: the same for every try.
    wants: [f64; ROWS],
    db: [f64; KNOBS],
    shares: Shares,
    // The nearest try so far: how far off, its gains, and the least it
    // loses within the points and past them. A room that asks a line for
    // more than its filters can give (a fall much shorter than the line
    // is long, beside a long one) is never met, and the tries then
    // wander. The nearest is kept.
    best: (f64, [f64; KNOBS], f64, f64),
    tries: usize,
}

impl Going {
    fn from(want: &[f64; MOST], wants: [f64; ROWS], first: &[f64; KNOBS], known: &Shares) -> Self {
        Self {
            want: *want,
            wants,
            db: *first,
            shares: *known,
            best: (f64::INFINITY, *first, 0.0, 0.0),
            tries: 0,
        }
    }

    // One try, with `loss` to try it on, and whether it was the last.
    fn tried(&mut self, loss: &mut Loss, at: &Places) -> bool {
        loss.put(&self.db, at);
        let tried = loss.tried(&self.db, &self.wants, at, &mut self.shares);
        if tried.off < self.best.0 && self.db.iter().all(|d| d.is_finite()) {
            self.best = (tried.off, self.db, tried.least, tried.past);
        }
        self.tries += 1;
        if tried.astray < NEAR || self.tries == TRIES {
            return true;
        }
        // The whole way to the new answer at first, and then half:
        // where the gains are large the whole way overshoots and
        // the tries swing either side of it.
        let next = solve(&self.shares, &self.wants, at);
        let step = if self.tries == 1 { 1.0 } else { 0.5 };
        self.db
            .iter_mut()
            .zip(next)
            .for_each(|(db, next)| *db += step * (next - *db));
        false
    }

    // Leaves `loss` as it is to be. Gives back the gains it ended with
    // and whether it came to what was asked with no need to be turned
    // down.
    fn ended(&self, loss: &mut Loss, at: &Places, closely: bool) -> ([f64; KNOBS], bool) {
        // If no try came out a number, the line falls as asked in the
        // middle at every pitch: a room, if not the one asked for.
        let asked = &self.want[..at.count];
        let shortest = asked.iter().fold(f64::MIN, |a, b| a.max(*b));
        let (off, mut db, least, past) = match self.best.0.is_finite() {
            true => self.best,
            false => {
                let mut flat = [0.0; KNOBS];
                flat[KNOBS - 1] = self.want[at.count / 2];
                (0.0, flat, flat[KNOBS - 1], flat[KNOBS - 1])
            }
        };
        loss.put(&db, at);
        let heard = at.heard.map(|turn| loss.db_of(turn));
        let least = heard.into_iter().fold(least, f64::max);
        // The steps of a shelf in the middle stand up between the
        // pitches a try is looked at, and a line can gain there with
        // every one of those as it should be. So where there is one the
        // line is gone over closely.
        let (least, past) = match at.two > 0 {
            true => {
                let (within, beyond) = loss.gone_over(at, CLOSELY);
                (least.max(within), past.max(beyond))
            }
            false => (least, past),
        };
        // The nearest try meets the points as nearly as it can, but
        // between them or past the last it may lose less than any
        // pitch asked, or nothing, and a line that loses nothing
        // rings for ever and one that gains grows without end. Where
        // it comes near that anywhere, the whole line is turned down
        // until it loses the least that was asked and a little over,
        // since what is looked at is a pitch here and there. A room
        // that can be met never comes near.
        let near = least > LEAST * shortest || past > LEAST_PAST * shortest;
        let met = !near && off <= UNMET;
        let mut gives = least.max(past);
        if !met {
            let deepest = asked.iter().fold(0.0f64, |a, b| a.min(*b));
            let down = (shortest - gives).min(0.0) + OVER * deepest;
            db[KNOBS - 1] += down;
            gives += down;
        }
        loss.put(&db, at);
        loss.gives = gives;
        loss.closely = match closely {
            true => {
                let (within, beyond) = loss.gone_over(at, CLOSELY / 2);
                (within.max(beyond) / gives).clamp(0.0, 1.0)
            }
            false => 1.0,
        };
        (db, met)
    }
}

// How much of a fit is done for each sample of the room while it sounds:
// a try is a filter's gain worked out at every pitch it is looked at, so
// many of those. It is a few in a hundred of a core for as long as it
// takes, whatever the room: one of five points is there in two to ten
// thousandths of a second, one of ten in nine to eighteen, and one of ten
// with narrow ones among them in up to thirty-five.
const FITTED_A_SAMPLE: usize = 24;

// What is next in a fit.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Next {
    Nothing,
    // The points put where they go, one way of holding them.
    Places,
    // What their filters give, and the first line's first gains.
    Shares,
    // A try at a line.
    Try,
}

// All eight lines' losses being worked out for a decay, a piece at a
// time: ten points take as long as twenty of the smallest buffers a host
// asks for. Which room it comes to does not go by how it was cut up.
struct Fit {
    next: Next,
    decay: Decay,
    rate: f32,
    wants: [[f64; MOST]; N],
    // Of the ways a room is held (`HOLDS`) which this is.
    way: usize,
    // How many of the lines are done.
    done: usize,
    met: bool,
    at: Places,
    small: Shares,
    going: Going,
    // The first line's gains, and what its filters were found to give:
    // every other begins from those.
    found: [f64; KNOBS],
    known: Shares,
    made: [Loss; N],
    // As the first way had them, for a room that no way can meet, and then
    // as the nearest to it that could be.
    first: [Loss; N],
    // What was asked, before a way of holding it put points to it, and
    // once no way has met that, how far the looking for what can be is.
    whole: (Decay, [[f64; MOST]; N]),
    // The same as it is being tried, with its ways made less steep or not.
    asked: (Decay, [[f64; MOST]; N]),
    eased: Option<Easing>,
    // How many samples until the next piece.
    wait: usize,
}

impl Fit {
    // Never a part of what calls it, whose stack it would stand on for as
    // long as that goes on.
    #[inline(never)]
    fn new() -> Box<Self> {
        let decay = Decay::default();
        let none = [[0.0; FILTERS]; ROWS];
        Box::new(Self {
            next: Next::Nothing,
            decay,
            rate: 0.0,
            wants: [[0.0; MOST]; N],
            way: 0,
            done: 0,
            met: true,
            at: Places::new(&decay, 48_000.0, &HOLDS[0], &[-1.0; MOST]),
            small: none,
            going: Going::from(&[0.0; MOST], [0.0; ROWS], &[0.0; KNOBS], &none),
            found: [0.0; KNOBS],
            known: none,
            made: [Loss::default(); N],
            first: [Loss::default(); N],
            whole: (decay, [[0.0; MOST]; N]),
            asked: (decay, [[0.0; MOST]; N]),
            eased: None,
            wait: 0,
        })
    }

    // Whether one line is being tried for all of them.
    fn alone(&self) -> bool {
        self.eased.is_some_and(|at| !at.all)
    }

    fn is_on(&self) -> bool {
        self.next != Next::Nothing
    }

    fn begin(&mut self, decay: &Decay, rate: f32, wants: [[f64; MOST]; N]) {
        (self.decay, self.rate, self.wants) = (*decay, rate, wants);
        (self.whole, self.eased) = ((*decay, wants), None);
        self.asked = self.whole;
        (self.way, self.wait, self.next) = (0, 1, Next::Places);
    }

    // The lines are alike but for their length, so the gains are found
    // for the middle one, and each other begins from those in proportion,
    // which is all but there.
    fn line(&self) -> usize {
        match self.done {
            0 if self.alone() => N - 1,
            0 => N / 2,
            n if n <= N / 2 => n - 1,
            n => n,
        }
    }

    // On to the next way of holding the room, if there is one unlike those
    // tried. With no narrow point how far one reaches makes no difference.
    fn another(&mut self) -> bool {
        for (way, hold) in HOLDS.iter().enumerate().skip(self.way + 1) {
            let points = self.decay.points();
            let narrow = points.iter().any(|point| point.own_width().is_some());
            if hold.off && !HOLDS[self.way].off {
                let (decay, wants) = self.asked;
                let Some(decay) = stood_off(&decay, &wants[N / 2], self.rate) else {
                    return false;
                };
                (self.decay, self.wants) = (decay, wants);
            } else if hold.level && !HOLDS[self.way].level {
                let (decay, wants) = levelled(&self.decay, &self.wants, self.rate);
                if decay == self.decay {
                    continue;
                }
                (self.decay, self.wants) = (decay, wants);
            } else if !narrow || (self.eased.is_some() && SKIPPED.contains(&way)) {
                continue;
            }
            self.way = way;
            return true;
        }
        false
    }

    // On to the next try at a room no way could meet, with the ways between
    // its points made less steep, if there is one.
    fn eases(&mut self) -> bool {
        let (decay, asked) = self.whole;
        let count = decay.count;
        let hz = placed(&decay, self.rate);
        let middle = asked[N / 2];
        let longest = middle[..count].iter().fold(f64::MIN, |a, b| a.max(*b));
        let gentle = STEEP_LEAST * -longest;
        let mut at = match self.eased {
            None => {
                let steepest = (1..count)
                    .map(|k| (middle[k] - middle[k - 1]).abs() / (hz[k] / hz[k - 1]).log2())
                    .fold(0.0, f64::max);
                let steps = (steepest / gentle).max(1.0).log(STEEP_STEP);
                Easing {
                    met: 0,
                    not: steps.ceil() as usize,
                    tried: 0,
                    all: false,
                }
            }
            Some(at) if at.all => {
                if self.met {
                    self.first = self.made;
                }
                if self.met || at.tried == 0 {
                    return false;
                }
                Easing {
                    met: at.tried.saturating_sub(BACK),
                    ..at
                }
            }
            Some(at) if self.met => Easing {
                met: at.tried,
                ..at
            },
            Some(at) => Easing {
                not: at.tried,
                ..at
            },
        };
        at.all |= at.not <= at.met + 1;
        at.tried = if at.all {
            at.met
        } else {
            (at.met + at.not) / 2
        };
        self.eased = Some(at);
        // The longer of two pitches stays, and the shorter comes up to it.
        let steep = gentle * STEEP_STEP.powi(at.tried as i32);
        let mut under = [[0.0; MOST]; MOST];
        for (k, under) in under.iter_mut().enumerate().take(count) {
            *under = hz.map(|hz_of| match hz_of > 0.0 {
                true => steep * (hz_of / hz[k]).log2().abs(),
                false => 0.0,
            });
        }
        (self.decay, self.way) = (decay, 0);
        self.wants = asked.map(|asked| {
            // Every line as the middle one, by how long it is.
            let long = asked[0] / middle[0];
            let mut want = asked;
            for (k, want) in want.iter_mut().enumerate().take(count) {
                *want = (0..count)
                    .map(|j| asked[j] - long * under[k][j])
                    .fold(f64::MIN, f64::max);
            }
            want
        });
        self.asked = (self.decay, self.wants);
        true
    }

    // The next piece, and whether that was the last.
    fn step(&mut self) -> bool {
        match self.next {
            Next::Nothing => return true,
            Next::Places => {
                let (hold, middle) = (&HOLDS[self.way], &self.wants[N / 2]);
                self.at = Places::new(&self.decay, self.rate, hold, middle);
                self.next = Next::Shares;
            }
            Next::Shares => {
                self.small = shares(&self.at);
                (self.done, self.met, self.next) = (0, true, Next::Try);
                let want = &self.wants[self.line()];
                let wants = self.at.wants(want);
                let begun = solve(&self.small, &wants, &self.at);
                self.going = Going::from(want, wants, &begun, &self.small);
            }
            Next::Try => {
                let line = self.line();
                if self.going.tried(&mut self.made[line], &self.at) {
                    return self.lined(line);
                }
            }
        }
        false
    }

    // A line is done: the next one, or the next way, or the end.
    fn lined(&mut self, line: usize) -> bool {
        let alone = self.alone();
        let closely = self.done == 0 && !alone;
        let (db, met) = self.going.ended(&mut self.made[line], &self.at, closely);
        if self.done == 0 {
            (self.found, self.known) = (db, self.going.shares);
        }
        self.met &= met;
        self.done += 1;
        // The first way is seen through whatever comes of it, since it is
        // what a room has that no way can meet. Of the rest, one line
        // that cannot be met is enough to go on to the next.
        let first = self.way == 0 && self.eased.is_none();
        if self.done < N && !alone && (self.met || first) {
            let want = &self.wants[self.line()];
            let first = self.found.map(|db| db * want[0] / self.wants[N / 2][0]);
            self.going = Going::from(want, self.at.wants(want), &first, &self.known);
            return false;
        }
        if first {
            self.first = self.made;
        }
        let short = !self.met || self.eased.is_some();
        if (!self.met && self.another()) || (short && self.eases()) {
            self.next = Next::Places;
            return false;
        }
        if short {
            self.made = self.first;
        }
        self.next = Next::Nothing;
        true
    }

    // A sample has gone by, and whether the fit is done with it.
    fn went_on(&mut self) -> bool {
        self.wait -= 1;
        if self.wait > 0 {
            return false;
        }
        let (lines, alone) = (self.done, self.alone());
        let done = self.step();
        let filters = self.at.used + self.at.two;
        // The first line was gone over closely as it ended, and so was any
        // with a shelf in it.
        let first = (lines == 0 && !alone) as usize * (CLOSELY / 2);
        let shelf = (self.at.two > 0) as usize * CLOSELY;
        let over = match self.done > lines {
            true => (first + shelf) * OCTAVES,
            false => 0,
        };
        self.wait = ((self.at.rows().len() + over) * filters).div_ceil(FITTED_A_SAMPLE);
        done
    }
}

// How many pitches to the octave a line is gone over at, and how many
// octaves under half the rate it begins.
const CLOSELY: usize = 12;
const OCTAVES: usize = 13;

impl Loss {
    // The least the line loses, as a gain in dB, at any of many pitches
    // from the first point to the last, and at any past them.
    fn gone_over(&self, at: &Places, closely: usize) -> (f64, f64) {
        let rows = at.rows();
        let within = rows[ENDS + LEVELLED].phi..=rows[rows.len() - 1].phi;
        let (mut least, mut past) = (f64::MIN, f64::MIN);
        for step in 0..closely * OCTAVES {
            let down = 2f64.powf(-(step as f64) / closely as f64);
            let phi = (PI * down * 0.5).sin().powi(2);
            // One logarithm for them all, where `db_of` takes one each.
            let filters = &self.filters[..self.used];
            let power: f64 = filters.iter().map(|c| filter_power(c, phi)).product();
            let gives = 20.0 * self.gain.log10() + 10.0 * power.log10();
            match within.contains(&phi) {
                true => least = least.max(gives),
                false => past = past.max(gives),
            }
        }
        (least, past)
    }

    // How many dB the line gives each time round, at `turn`.
    fn db_of(&self, turn: f64) -> f64 {
        let phi = (turn * 0.5).sin().powi(2);
        let filtered: f64 = self.filters[..self.used]
            .iter()
            .map(|c| filter_db(c, phi))
            .sum();
        20.0 * self.gain.log10() + filtered
    }

    fn put(&mut self, db: &[f64; KNOBS], at: &Places) {
        self.gain = 10f64.powf(db[KNOBS - 1] / 20.0);
        self.lifted = self.gain;
        let mut new = [[1.0, 0.0, 0.0, 0.0, 0.0]; HALVES];
        for ((new, filter), db) in new.iter_mut().zip(&at.filters).zip(db).take(at.used) {
            *new = filter.made(*db);
        }
        for (j, k) in at.twos[..at.two].iter().enumerate() {
            new[at.used + j] = at.filters[*k].more(db[*k]).unwrap_or(new[at.used + j]);
        }
        (self.filters, self.used, self.two) = (new, at.used + at.two, at.two);
    }

    // Whether these are the same filters moved a little, or others: more or
    // fewer, or one that is 12 dB from what it was over all or at the pitch
    // it stands at. A setting that glides never moves one so far at once.
    fn is_like(&self, new: &Self) -> bool {
        let near = |(was, is): (&[f64; 5], &[f64; 5])| {
            was == is
                || (0.25..=4.0).contains(&(is[0] / was[0]))
                    && [was, is].into_iter().all(|c| !parted(was, is, middle(c)))
        };
        let mut both = self.filters.iter().zip(&new.filters).take(new.used);
        (self.used, self.two) == (new.used, new.two) && both.all(near)
    }

    // These filters. What was remembered was shaped by what they were, and
    // under other numbers it means something else: one that lifts by 60 dB
    // what the one before it cut would lift the slip as well, and a bang
    // many times the size of anything that went in would come out. So it is
    // put over into what means the same to the new ones; and others than
    // these begin with nothing, which cannot ring up, since a line gives
    // less than it is given at every pitch.
    fn take(&mut self, new: &Self, others: bool) {
        let mut z = [[0.0; 2]; HALVES];
        if !others {
            for (k, z) in z.iter_mut().enumerate().take(self.used) {
                let (was, is) = (&self.filters[k], &new.filters[k]);
                *z = match was == is {
                    true => self.z[k],
                    false => Charge::of(is).back(Charge::of(was).out(self.z[k])),
                };
            }
        }
        *self = Self { z, ..*new };
    }

    // What the filters as they stand really give, against what
    // `shares` said they would, and the shares put right by it.
    fn tried(
        &self,
        db: &[f64; KNOBS],
        wants: &[f64; ROWS],
        at: &Places,
        shares: &mut Shares,
    ) -> Tried {
        let mut out = Tried {
            astray: 0.0,
            off: 0.0,
            least: f64::MIN,
            past: f64::MIN,
        };
        let filters = Given::by(&self.filters[..at.used]);
        let more = (at.two > 0).then(|| Given::by(&self.filters[at.used..self.used]));
        let rows = at.rows().iter().zip(shares).zip(wants);
        for (r, ((row, share), wanted)) in rows.enumerate() {
            let mut all = filters.at(row.phi, at.used);
            if let Some(more) = &more {
                let more = more.at(row.phi, at.two);
                let twos = at.twos[..at.two].iter().zip(more);
                twos.for_each(|(k, more)| all[*k] += more);
            }
            let own = db[KNOBS - 1];
            let (mut given, mut meant) = (own, own);
            for k in 0..at.used {
                let gives = all[k];
                given += gives;
                meant += share[k] * db[k];
                // Dividing by a hair says nothing, and a filter
                // asked for more than it can give may give nothing
                // at all at a pitch, which says nothing either.
                if db[k].abs() > 0.1 && gives.is_finite() {
                    share[k] = gives / db[k];
                }
            }
            let astray = ((given - meant) / wanted).abs();
            // A try that is not a number anywhere is as far off as
            // can be: `max` alone would pass over it.
            out.astray = match astray.is_finite() {
                true => out.astray.max(astray),
                false => f64::INFINITY,
            };
            out.off += ((given / wanted - 1.0) * row.counts).powi(2);
            let least = if r < ENDS {
                &mut out.past
            } else {
                &mut out.least
            };
            *least = least.max(given);
        }
        if !out.off.is_finite() || !out.astray.is_finite() {
            out.off = f64::INFINITY;
        }
        out
    }

    // The line's loss each time round, to be `want` dB at each point
    // and near a straight line between (`Going`), all at once.
    fn set(&mut self, want: &[f64; MOST], at: &Places, first: &[f64; KNOBS], known: &Shares) {
        let mut going = Going::from(want, at.wants(want), first, known);
        while !going.tried(self, at) {}
        going.ended(self, at, false);
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let x = x as f64 * self.lifted;
        // Five points, which is most rooms, is five filters known
        // beforehand, which a compiler lays out flat; any other
        // number is counted as it goes.
        let y = match self.used {
            5 => through::<5>(&self.filters, &mut self.z, x),
            used => self.filters[..used]
                .iter()
                .zip(&mut self.z)
                .fold(x, |x, (c, z)| step(c, z, x)),
        };
        // A line never hands on what is not a number, or is beyond
        // any sound: it forgets and gives silence, once, where
        // otherwise the whole room would be lost for good.
        if y.abs() < 1e6 {
            return y as f32;
        }
        self.z = [[0.0; 2]; HALVES];
        0.0
    }
}

#[inline(always)]
fn step(c: &[f64; 5], z: &mut [f64; 2], x: f64) -> f64 {
    let y = c[0] * x + z[0];
    z[0] = c[1] * x - c[3] * y + z[1];
    z[1] = c[2] * x - c[4] * y;
    y
}

#[inline(always)]
fn through<const K: usize>(
    filters: &[[f64; 5]; HALVES],
    z: &mut [[f64; 2]; HALVES],
    x: f64,
) -> f64 {
    (0..K).fold(x, |x, k| step(&filters[k], &mut z[k], x))
}

// The eight lines' losses side by side, which is how a processor takes
// two or more of them at once: ten points are eighty filters a sample,
// and are most of what such a room costs. It is what each `Loss` gives by
// itself, to the bit. While it is `on` what the filters remember is here
// and not in the losses.
struct Abreast {
    on: bool,
    // Whether this processor takes four of them at once, asked for once.
    wide: bool,
    used: usize,
    gain: [f64; N],
    filters: [[[f64; N]; 5]; HALVES],
    z: [[[f64; N]; 2]; HALVES],
}

abreast! {
    // A sample of each line through all of its filters.
    fn through_all(
        filters: &[[[f64; N]; 5]],
        z: &mut [[[f64; N]; 2]; HALVES],
        y: &mut [f64; N],
    ) {
        for (c, [z0, z1]) in filters.iter().zip(z) {
            for i in 0..N {
                let x = y[i];
                let out = c[0][i] * x + z0[i];
                z0[i] = c[1][i] * x - c[3][i] * out + z1[i];
                z1[i] = c[2][i] * x - c[4][i] * out;
                y[i] = out;
            }
        }
    }
}

impl Abreast {
    #[inline(never)]
    fn new() -> Box<Self> {
        Box::new(Self {
            on: false,
            wide: wide(),
            used: 0,
            gain: [1.0; N],
            filters: [[[0.0; N]; 5]; HALVES],
            z: [[[0.0; N]; 2]; HALVES],
        })
    }

    // Takes the losses over. They are all of one room, so each has as many
    // filters as the next.
    fn take(&mut self, losses: &[Loss; N]) {
        (self.on, self.used) = (true, losses[0].used);
        debug_assert!(losses.iter().all(|loss| loss.used == self.used));
        for (i, loss) in losses.iter().enumerate() {
            self.gain[i] = loss.lifted;
            for k in 0..self.used {
                for (c, own) in self.filters[k].iter_mut().zip(loss.filters[k]) {
                    c[i] = own;
                }
                for (z, own) in self.z[k].iter_mut().zip(loss.z[k]) {
                    z[i] = own;
                }
            }
        }
    }

    // Gives back what it remembers, to lines that are to be something else.
    fn give_back(&mut self, losses: &mut [Loss; N]) {
        if !std::mem::take(&mut self.on) {
            return;
        }
        for (i, loss) in losses.iter_mut().enumerate() {
            for k in 0..self.used {
                loss.z[k] = self.z[k].map(|z| z[i]);
            }
        }
    }

    #[inline]
    fn next(&mut self, x: &mut [f32; N]) {
        let mut y: [f64; N] = std::array::from_fn(|i| x[i] as f64 * self.gain[i]);
        let filters = &self.filters[..self.used];
        through_all(self.wide, filters, &mut self.z, &mut y);
        // As `Loss::next` has it: what is no sound is silence, once.
        for i in 0..N {
            x[i] = match y[i].abs() < 1e6 {
                true => y[i] as f32,
                false => {
                    self.z.iter_mut().flatten().for_each(|z| z[i] = 0.0);
                    0.0
                }
            };
        }
    }
}

// A mix that spreads each channel evenly over all, and loses nothing.
#[inline]
fn hadamard(x: &mut [f32; N]) {
    let mut span = 1;
    while span < N {
        let mut i = 0;
        while i < N {
            for j in i..i + span {
                let (a, b) = (x[j], x[j + span]);
                x[j] = a + b;
                x[j + span] = a - b;
            }
            i += 2 * span;
        }
        span *= 2;
    }
    // One over the root of the width, so nothing is gained or lost.
    x.iter_mut()
        .for_each(|v| *v *= std::f32::consts::FRAC_1_SQRT_2 * 0.5);
}

// The same with so much of each channel left where it is, from `EVENLY`,
// which is the mix above, to one, which is none at all. However much that
// is it loses nothing, so it can be moved as a room rings. By itself and
// not inlined: with this in the way of it the mix above, which is what
// nearly every room has, costs a tenth of the room more.
#[inline(never)]
fn part_mix(x: &mut [f32; N], stays: f32, goes: f32) {
    // Each channel and the one it is turned with, eight at a time.
    let (on, off) = (stays, -stays);
    let y: [f32; N] = {
        let own = [on, off, on, off, on, off, on, off];
        std::array::from_fn(|i| own[i] * x[i] + goes * x[i ^ 1])
    };
    let z: [f32; N] = {
        let own = [on, on, off, off, on, on, off, off];
        std::array::from_fn(|i| own[i] * y[i] + goes * y[i ^ 2])
    };
    let own = [on, on, on, on, off, off, off, off];
    *x = std::array::from_fn(|i| own[i] * z[i] + goes * z[i ^ 4]);
}
const EVENLY: f32 = std::f32::consts::FRAC_1_SQRT_2;

// How much of each channel the diffuser's mixes leave where it is, and the
// loop's, in a room so sparse.
fn staying(size: f32, own: f32, asked: f32) -> [f32; 2] {
    let asked = if asked.is_nan() {
        0.0
    } else {
        asked.clamp(0.0, 1.0)
    };
    let sparse = own + asked * (1.0 - 0.4 * own);
    if sparse <= 0.0 {
        return [EVENLY; 2];
    }
    let most = [SPARSE.0 * size.powf(SPARSE_GOES), SPARSE.1];
    most.map(|most| {
        let turn = EVEN + (most - EVEN) * sparse.powf(SPARSE_BY);
        turn.to_radians().cos()
    })
}

// A mix that sends each channel mostly back to itself and a little
// to all, and loses nothing: enough to share the sound round the
// loop without locking its lines together.
#[inline]
fn householder(x: &mut [f32; N]) {
    let sum: f32 = x.iter().sum::<f32>() * (2.0 / N as f32);
    x.iter_mut().for_each(|v| *v -= sum);
}

// Numbers that look scattered and are the same every time.
pub(crate) struct Scatter(pub(crate) u32);

impl Scatter {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
}

struct Step {
    lines: Bank,
    // Each channel's delay at a size of one, in samples.
    secs: [f32; N],
    from: [usize; N],
    turned: [f32; N],
}

// How long a moved predelay takes to get where it was sent. Short
// enough to be there as a hand stops, long enough that the fade
// between the two places is heard as neither a click nor a flutter.
const MOVE_MS: f32 = 30.0;

/// What holds the sound back before the room (`Reverb::set_predelay`),
/// for a plugin with something of its own between the two. Moved, it
/// makes neither a click nor a bend of pitch, and it is exact to the
/// sample.
//
// Both sides side by side,
// at the host's own rate, so that a predelay is a whole number of the
// host's samples whatever rate the room runs at.
//
// Moved, it is read at the place it was and at the place it is sent,
// and fades from the one to the other. A read that slid from one to
// the other would bend the pitch of all that was in it on the way,
// and one that jumped would click. Sent somewhere else before it is
// there, it finishes the fade it is in and then goes to wherever it
// was sent last.
pub struct Predelay {
    line: Vec<[f32; 2]>,
    // How many samples there is room for, less one.
    mask: usize,
    at: usize,
    // How many samples have been written since a reset: anything
    // older reads as nought (see `Bank`).
    fresh: usize,
    rate: f32,
    // In samples: where it is read, where it is fading to, and where
    // it was last asked to be.
    from: usize,
    to: usize,
    asked: usize,
    // What a render holds the sound back by whatever was asked for,
    // and is in all three.
    held: usize,
    // How far the fade has come, 0 to 1, and how much of it a sample is.
    along: f32,
    pace: f32,
}

impl Predelay {
    pub fn new(rate: f32) -> Self {
        let room = (samples(PREDELAY_MS, rate) + 1 + LONGEST_HELD).next_power_of_two();
        Self {
            line: vec![[0.0; 2]; room],
            mask: room - 1,
            at: 0,
            fresh: 0,
            rate,
            from: 0,
            to: 0,
            asked: 0,
            held: 0,
            along: 0.0,
            pace: 1000.0 / (MOVE_MS * rate),
        }
    }

    /// For how long, in milliseconds, up to `PREDELAY_MS`.
    pub fn ask(&mut self, ms: f32) {
        let ms = match ms.is_nan() {
            true => 0.0,
            false => ms.clamp(0.0, PREDELAY_MS),
        };
        self.asked = samples(ms, self.rate) + self.held;
        // With nothing in it yet there is nothing to fade from.
        if self.fresh == 0 {
            self.land();
        }
    }

    // By this many samples more than it is asked for, from here on and
    // at once.
    fn hold(&mut self, held: usize) {
        self.asked = self.asked - self.held + held;
        self.held = held;
        self.land();
    }

    // At once where it was last asked to be.
    fn land(&mut self) {
        (self.from, self.to, self.along) = (self.asked, self.asked, 0.0);
    }

    pub fn reset(&mut self) {
        self.fresh = 0;
        self.land();
    }

    #[inline]
    fn tap(&self, back: usize) -> [f32; 2] {
        match back < self.fresh {
            true => self.line[self.at.wrapping_sub(back) & self.mask],
            false => [0.0; 2],
        }
    }

    /// A sample in and the one from a predelay ago out. `shut` is a
    /// frozen room: what comes in then is not kept, or the last of it
    /// would come out into the room once that is let go.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32, shut: bool) -> (f32, f32) {
        self.at = (self.at + 1) & self.mask;
        self.line[self.at] = match shut {
            true => [0.0; 2],
            false => [left, right],
        };
        self.fresh = (self.fresh + 1).min(self.mask + 1);
        if self.from == self.to {
            if self.asked == self.to {
                // With no predelay the sound goes on as it came,
                // frozen or not: the room itself shuts it out.
                if self.to == 0 {
                    return (left, right);
                }
                let [left, right] = self.tap(self.to);
                return (left, right);
            }
            (self.to, self.along) = (self.asked, 0.0);
        }
        self.along += self.pace;
        let new = self.tap(self.to);
        if self.along >= 1.0 {
            self.from = self.to;
            return (new[0], new[1]);
        }
        let share = self.along * self.along * (3.0 - 2.0 * self.along);
        let old = self.tap(self.from);
        let [left, right] = std::array::from_fn(|ch| old[ch] + (new[ch] - old[ch]) * share);
        (left, right)
    }
}

// The nearest whole number of samples to `ms` at `rate`.
fn samples(ms: f32, rate: f32) -> usize {
    (ms as f64 * 0.001 * rate as f64).round() as usize
}

// How loud each pitch is let into the room itself, where its first
// echoes are a recording's: they have the tone of the place already and
// this gives it to what follows. On the way in, so that a frozen room
// keeps what it has, and faded from one to the next.
#[derive(Debug, Clone, Default)]
struct Tone {
    now: Option<[Loss; 2]>,
    to: Option<[Loss; 2]>,
    // How much of the fade is left, and how much of it a sample is.
    left: f32,
    pace: f32,
}

// What the filters are asked for under what is wanted, in dB: they are
// made to turn down, and are fitted by how far off they are as a share.
const TONE_UNDER: f32 = 6.0;

impl Tone {
    // One for these dB at `tone_hz`.
    fn made(db: &[f32; TONES], rate: f32) -> Loss {
        let points: [Point; TONES] = std::array::from_fn(|k| Point {
            hz: tone_hz(k),
            secs: 1.0,
            wide: 0.0,
            stands: Stands::Bell,
        });
        let at = Places::new(&Decay::of(&points), rate, &HOLDS[0], &[-1.0; MOST]);
        let over = db.iter().fold(f32::MIN, |a, b| a.max(*b)) + TONE_UNDER;
        let mut want = [0.0; MOST];
        for (want, db) in want.iter_mut().zip(db) {
            *want = (db - over) as f64;
        }
        let small = shares(&at);
        let mut loss = Loss::default();
        loss.set(&want, &at, &solve(&small, &at.wants(&want), &at), &small);
        loss.gain *= 10f64.powf(over as f64 / 20.0);
        loss.lifted = loss.gain;
        loss
    }

    fn set(&mut self, of: Option<&FirstEchoes>, rate: f32, at_once: bool) {
        // One that was still on its way is there now.
        if self.left > 0.0 {
            self.now = self.to.take();
        }
        self.to = of.map(|of| [of.toned().at(of.tone(), rate); 2]);
        (self.left, self.pace) = (1.0, 1000.0 / (MOVE_MS * rate));
        if at_once {
            self.left = self.pace;
        }
    }

    fn reset(&mut self) {
        if self.left > 0.0 {
            (self.now, self.left) = (self.to.take(), 0.0);
        }
        for loss in self.now.iter_mut().flatten() {
            loss.z = [[0.0; 2]; HALVES];
        }
    }

    #[inline]
    fn next(&mut self, x: [f32; 2]) -> [f32; 2] {
        let through = |way: &mut Option<[Loss; 2]>| match way {
            Some(way) => std::array::from_fn(|ch| way[ch].next(x[ch])),
            None => x,
        };
        let now = through(&mut self.now);
        if self.left == 0.0 {
            return now;
        }
        let to = through(&mut self.to);
        self.left -= self.pace;
        if self.left <= 0.0 {
            (self.now, self.left) = (self.to.take(), 0.0);
            return to;
        }
        let left = self.left * self.left * (3.0 - 2.0 * self.left);
        std::array::from_fn(|ch| to[ch] + (now[ch] - to[ch]) * left)
    }
}

/// `Tone`'s filter at the rates a room mostly runs at, worked out when
/// a recording is read and not when it is first played: it is a tenth
/// of a small buffer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Toned([(f32, Loss); 2]);

impl Toned {
    pub fn new(db: &[f32; TONES]) -> Self {
        Self([44_100.0, 48_000.0].map(|rate| (rate, Tone::made(db, rate))))
    }

    fn at(&self, db: &[f32; TONES], rate: f32) -> Loss {
        let known = self.0.iter().find(|(at, _)| *at == rate);
        known.map_or_else(|| Tone::made(db, rate), |(_, loss)| *loss)
    }
}

pub struct Reverb {
    predelay: Predelay,
    // The rate the room itself runs at: the host's, or a half or a
    // quarter of it (`HIGHEST_OWN_RATE`).
    rate: f32,
    halvings: usize,
    taps: [Taps; MOST_HALVINGS],
    // For each side, a half-band for each halving on the way down to
    // the room's rate and on the way back up, the host's samples
    // gathered until there are enough for one of the room's, and
    // the room's last brought back up, given out one at a time.
    down: [[Half; MOST_HALVINGS]; 2],
    up: [[Half; MOST_HALVINGS]; 2],
    gathered: [[f32; 1 << MOST_HALVINGS]; 2],
    given: [[f32; 1 << MOST_HALVINGS]; 2],
    at: usize,
    steps: Vec<Step>,
    // The step inside the loop.
    scatter: Step,
    // What each of that step's lines keeps of what goes through it, and
    // where that is on its way to (`share_out`), if it is.
    kept: [f32; N],
    kept_want: [f32; N],
    sharing: bool,
    // How many steps longer the step is than its size has it
    // (`SCATTER_STEP`), and how much of the sound goes into the lines and
    // how much into it.
    longer: i32,
    into: [f32; 2],
    into_want: [f32; 2],
    // How much of a channel each mix leaves where it is, in the diffuser
    // and in the loop (`part_mix`), and where that is on its way to.
    stays: [f32; 2],
    stays_want: [f32; 2],
    // And how much of it goes to another, which is the rest of it.
    goes: [f32; 2],
    // Whether both are the even mix, and whether they are where they are
    // to be.
    even: bool,
    mixed: bool,
    lines: Bank,
    secs: [f32; N],
    // On the heap, as the fit is: a room is made on a stack that is the
    // host's, and handed about there.
    losses: Box<[Loss; N]>,
    abreast: Box<Abreast>,
    // What they were, and how much of that is left, for as long as they
    // are on their way from it.
    leaving: Box<[Loss; N]>,
    left: f32,
    // What they are to be, while that is being worked out, what was last
    // asked of them, and whether that was after the fit began.
    fit: Box<Fit>,
    asked: Option<(Decay, [[f64; MOST]; N])>,
    again: bool,
    // Where each wandering line is in its wander, and its pace.
    turn: [f32; N],
    pace: [f32; N],
    // What each wandering line's allpass last gave.
    passed: [f32; N],
    wander: f32,
    // How loud the first echoes are and what follows them, and where
    // each is on its way to.
    near: [f32; 2],
    near_want: [f32; 2],
    frozen: bool,
    set: Option<Room>,
    // The rate of the host, and the most it is halved for a clean room.
    host_rate: f32,
    most: usize,
    style: Style,
    make: Make,
    steel: Steel,
    tops: [[Svf; 2]; 2],
    early: Early,
    walls: f32,
    walls_want: f32,
    breadth: Breadth,
    // A recorded room's first echoes in place of its own and of any
    // walls, for one made to have them (`with_echoes`), and whether it
    // has now.
    echoes: Option<Box<Echoes>>,
    tone: Tone,
    echoed: bool,
    // What gives the sound out to the loop over a while, for a room made
    // to (`with_swell`).
    swell: Option<Box<Swell>>,
    // The room to be made once the one there is has gone, and how much
    // of it is left.
    next: Option<Room>,
    veil: f32,
}

impl Reverb {
    /// A room for playing: above 64 kHz it runs at a half or a quarter
    /// of the host's rate (`HIGHEST_OWN_RATE`).
    pub fn new(host_rate: f32) -> Self {
        Self::halving(host_rate, PLAYING_HALVINGS)
    }

    /// A room for a render, which has no hurry: it runs at the host's
    /// own rate however high, with nothing over 24 kHz left out. It has
    /// no filters to wait for and waits as long as if it had, so that
    /// what is rendered lies where it was heard.
    pub fn whole(host_rate: f32) -> Self {
        Self::halving(host_rate, 0)
    }

    fn halving(host_rate: f32, most: usize) -> Self {
        let style = Style::default();
        let (halvings, rate) = halved(host_rate, most, &style.make());
        let mut scatter = Scatter(0x5eed_1234);
        let room = |secs: f32| (secs * SIZE.1 * rate) as usize + 8;
        let mut step = |longest: f32, most: f32| {
            // Each channel's delay falls in its own eighth of
            // the step, so none are bunched, and which channel
            // gets which is scattered.
            let mut order: [usize; N] = std::array::from_fn(|i| i);
            for i in (1..N).rev() {
                order.swap(i, (scatter.next() * (i + 1) as f32) as usize);
            }
            let secs =
                std::array::from_fn(|i| longest * (order[i] as f32 + scatter.next()) / N as f32);
            let mut from: [usize; N] = std::array::from_fn(|i| i);
            for i in (1..N).rev() {
                from.swap(i, (scatter.next() * (i + 1) as f32) as usize);
            }
            Step {
                lines: Bank::new((most * rate) as usize + 8),
                secs,
                from,
                turned: std::array::from_fn(|_| match scatter.next() < 0.5 {
                    true => -1.0,
                    false => 1.0,
                }),
            }
        };
        let steps = STEP_SECS
            .iter()
            .map(|secs| step(*secs, secs * SIZE.1))
            .collect();
        let within = step(SCATTER_SECS, SCATTER_MOST);
        // The loop's lines step evenly, as a ratio, from the shortest
        // to the longest, each nudged so no two are a simple ratio.
        let secs = std::array::from_fn(|i| {
            let along = (i as f32 + 0.6 * (scatter.next() - 0.5)) / (N - 1) as f32;
            LOOP_SECS.0 * (LOOP_SECS.1 / LOOP_SECS.0).powf(along.clamp(0.0, 1.0))
        });
        let mut reverb = Self {
            predelay: Predelay::new(host_rate),
            rate,
            halvings,
            taps: std::array::from_fn(|stage| design(stage, PLAYING_DB)),
            down: [[Half::new(); MOST_HALVINGS]; 2],
            up: [[Half::new(); MOST_HALVINGS]; 2],
            gathered: [[0.0; 1 << MOST_HALVINGS]; 2],
            given: [[0.0; 1 << MOST_HALVINGS]; 2],
            at: 0,
            steps,
            scatter: within,
            kept: [1.0; N],
            kept_want: [1.0; N],
            sharing: false,
            longer: 0,
            into: [1.0, 0.0],
            into_want: [1.0, 0.0],
            stays: [EVENLY; 2],
            stays_want: [EVENLY; 2],
            goes: [EVENLY; 2],
            even: true,
            mixed: true,
            lines: Bank::new(room(LOOP_SECS.1) + samples(2.0 * MOST_WANDER_MS, rate)),
            secs,
            losses: Box::new([Loss::default(); N]),
            abreast: Abreast::new(),
            leaving: Box::new([Loss::default(); N]),
            left: 0.0,
            fit: Fit::new(),
            asked: None,
            again: false,
            turn: [0.0; N],
            pace: [0.0; N],
            passed: [0.0; N],
            wander: 0.0,
            near: [0.0, 1.0],
            near_want: [0.0, 1.0],
            frozen: false,
            set: None,
            host_rate,
            most,
            style,
            make: style.make(),
            steel: Steel::new(rate),
            tops: [[Svf::new(rate); 2]; 2],
            early: Early::new(rate),
            walls: 0.0,
            walls_want: 0.0,
            breadth: Breadth::new(),
            echoes: None,
            tone: Tone::default(),
            echoed: false,
            swell: None,
            next: None,
            veil: 1.0,
        };
        reverb.become_of(style);
        reverb.set(&Room::default());
        reverb.reset();
        reverb
    }

    /// The same room, able to have a recorded one's first echoes
    /// (`set_echoes`). It is apart because it takes some hundreds of
    /// kilobytes, which a plugin with no use for them does not spend.
    /// Allocates.
    pub fn with_echoes(mut self) -> Self {
        // As high as it ever runs: each style's is its own.
        let highest = halved(self.host_rate, self.most, &Style::Clean.make()).1;
        let mut echoes = Echoes::new(highest.max(self.rate));
        echoes.at_rate(self.rate);
        self.echoes = Some(Box::new(echoes));
        self
    }

    /// The same room, able to come up slowly (`Room::swell`). It is apart
    /// for the reason `with_echoes` is: it takes a megabyte or more.
    /// Allocates.
    pub fn with_swell(mut self) -> Self {
        let highest = halved(self.host_rate, self.most, &Style::Clean.make()).1;
        let mut swell = Swell::new(highest.max(self.rate));
        swell.at_rate(self.rate);
        self.swell = Some(Box::new(swell));
        self
    }

    /// The first echoes it is to have from here on, a recording's own,
    /// or none and its own again. Once a block, whether they have
    /// changed or not. They take the place of its walls and are as loud
    /// as `Room::walls` has them, and what follows takes their tone.
    /// Before anything is heard they are there at once, and after that
    /// they are worked out a little a block and faded to. Never
    /// allocates. Does nothing in a room that was not made
    /// `with_echoes`.
    pub fn set_echoes(&mut self, want: Option<&FirstEchoes>) {
        let Some(echoes) = &mut self.echoes else {
            return;
        };
        let at_once = self.lines.fresh == 0;
        if echoes.tend(want, at_once) {
            self.tone.set(want, self.rate, at_once);
        }
        if self.echoed != want.is_some() {
            self.echoed = want.is_some();
            if let (Some(room), None) = (self.set, &self.next) {
                self.dress(&room);
                if at_once {
                    (self.near, self.walls) = (self.near_want, self.walls_want);
                }
            }
        }
    }

    /// Silence, with every length and the predelay where they are
    /// wanted. Quick: what is
    /// in the lines is marked as gone, not cleared.
    pub fn reset(&mut self) {
        self.predelay.reset();
        self.emptied();
        if let Some(room) = self.next.take() {
            self.made(&room);
            self.emptied();
        }
        self.fitted();
        self.veil = 1.0;
    }

    // Its style, and all that goes by it, on its own rate.
    fn become_of(&mut self, style: Style) {
        (self.style, self.make) = (style, style.make());
        (self.halvings, self.rate) = halved(self.host_rate, self.most, &self.make);
        let (playing, _) = halved(self.host_rate, PLAYING_HALVINGS, &self.make);
        let wait = |halvings| waits(&self.taps, halvings);
        self.predelay.hold(wait(playing) - wait(self.halvings));
        let (wander, rate) = (self.make.wander, self.rate);
        self.pace = std::array::from_fn(|i| wander.hz * wander.quicker.powi(i as i32) / rate);
        if self.make.steel {
            self.steel = Steel::new(rate);
        }
        if let Some(top) = self.make.top {
            // Butterworth's fourth order, in two.
            for side in &mut self.tops {
                *side = [Svf::new(rate); 2];
                for (one, q) in side.iter_mut().zip([0.541_2, 1.306_6]) {
                    one.set(top.min(0.45 * rate), q);
                }
            }
        }
        self.early.at_rate(rate);
        if let Some(echoes) = &mut self.echoes {
            echoes.at_rate(rate);
        }
        if let Some(swell) = &mut self.swell {
            swell.at_rate(rate);
        }
    }

    // Nothing left in it, and every length where it is wanted.
    fn emptied(&mut self) {
        self.near = self.near_want;
        (self.kept, self.sharing) = (self.kept_want, false);
        self.into = self.into_want;
        self.walls = self.walls_want;
        self.breadth.reset();
        self.early.reset();
        if let Some(echoes) = &mut self.echoes {
            echoes.reset();
        }
        if let Some(swell) = &mut self.swell {
            swell.reset();
        }
        self.tone.reset();
        self.steel.reset();
        self.tops.iter_mut().flatten().for_each(Svf::reset);
        let lines = self.make.wander.lines;
        self.turn = std::array::from_fn(|i| (i % lines) as f32 / lines as f32);
        self.passed = [0.0; N];
        self.down = [[Half::new(); MOST_HALVINGS]; 2];
        self.up = [[Half::new(); MOST_HALVINGS]; 2];
        self.gathered = [[0.0; 1 << MOST_HALVINGS]; 2];
        self.given = [[0.0; 1 << MOST_HALVINGS]; 2];
        self.at = 0;
        self.steps
            .iter_mut()
            .chain([&mut self.scatter])
            .map(|step| &mut step.lines)
            .chain([&mut self.lines])
            .for_each(Bank::clear);
        self.losses
            .iter_mut()
            .for_each(|loss| loss.z = [[0.0; 2]; HALVES]);
        self.abreast.on = false;
        self.left = 0.0;
    }

    /// The room as it is to be from here on. A change of size glides.
    /// Before anything is heard its times are there at once, which takes
    /// up to a few thousandths of a second with ten points; after that
    /// they are worked out a little a sample, and are there in two to
    /// ten thousandths of a second with five points, and in up to
    /// thirty-five with ten, some of them narrow.
    pub fn set(&mut self, room: &Room) {
        if self.set.as_ref() == Some(room) {
            return;
        }
        self.set = Some(*room);
        if room.style == self.style && self.next.is_none() {
            return self.made(room);
        }
        // Another make of room. What is there has to go first, unless
        // it has heard nothing yet.
        self.next = Some(*room);
        if self.lines.fresh == 0 {
            self.reset();
        }
    }

    fn made(&mut self, room: &Room) {
        if room.style != self.style {
            self.become_of(room.style);
            // At another rate: what was being worked out is for nothing.
            (self.fit.next, self.asked, self.again) = (Next::Nothing, None, false);
        }
        let size = room.size.clamp(SIZE.0, SIZE.1);
        let rate = self.rate;
        for step in &mut self.steps {
            let spread = self.make.spread;
            step.lines.ask(
                step.secs
                    .map(|secs| (secs * size * spread * rate).round().max(1.0)),
            );
        }
        let (secs, longer) = self.scatters(size, room);
        let want =
            (self.scatter.secs).map(|own| (own * secs / SCATTER_SECS * rate).round().max(1.0));
        match longer == self.longer {
            true => self.scatter.lines.ask(want),
            false => self.scatter.lines.fade_to(want),
        }
        self.longer = longer;
        (self.wander, self.frozen) = (
            room.wander.clamp(0.0, 1.0).powi(self.make.wander.goes),
            room.frozen,
        );
        self.lines
            .ask(self.secs.map(|secs| (secs * size * rate).round().max(4.0)));
        self.into_want = match self.make.full {
            true => {
                let round = self.rounds().iter().sum::<f32>() / (N as f32 * rate);
                let lines = (BURST_SECS * size / round).min(1.0);
                [lines.sqrt(), (1.0 - lines).sqrt()]
            }
            false => [1.0, 0.0],
        };
        self.stays_want = staying(size, self.make.sparse, room.sparse);
        if self.lines.fresh == 0 {
            self.stays = self.stays_want;
        }
        self.mix();
        if let Some(swell) = &mut self.swell {
            swell.ask(room.swell, middle_of(&room.decay));
            if self.lines.fresh == 0 {
                swell.reset();
            }
        }
        // A line loses, each time round, 60 dB times the share the
        // time once round is of the time asked: so every line falls
        // at the one rate.
        let rounds = self.rounds().map(|round| (round / self.rate) as f64);
        let want = |secs: f64| {
            room.decay
                .points
                .map(|point| -60.0 * secs / (point.secs as f64).max(0.05))
        };
        let asked = (room.decay, rounds.map(want));
        if self.asked != Some(asked) {
            self.asked = Some(asked);
            match self.fit.is_on() {
                // One under way is seen through, or a room that is moved
                // all the time would never be anywhere.
                true => self.again = true,
                false => self.fit.begin(&asked.0, rate, asked.1),
            }
        }
        if self.lines.fresh == 0 {
            self.fitted();
        }
        self.dress(room);
    }

    // What goes with how much of each channel the mixes leave.
    fn mix(&mut self) {
        self.goes = self.stays.map(|stays| (1.0 - stays * stays).sqrt());
        self.mixed = self.stays == self.stays_want;
        self.even = self.stays == [EVENLY; 2];
    }

    // The longest delay of the step that scatters, in seconds, and how many
    // steps that is over what it has for its size alone.
    // A frozen room is left as many over as it had, since a fade loses a
    // little of what it holds.
    fn scatters(&self, size: f32, room: &Room) -> (f32, i32) {
        let few = SCATTER_FEW * size;
        if !self.make.full {
            return (few, 0);
        }
        let own = few.max(SCATTER_SECS * size.min(1.0).powf(SCATTER_GOES));
        let length = |longer: i32| (own * SCATTER_STEP.powi(longer)).min(SCATTER_MOST);
        if room.frozen {
            return (length(self.longer), self.longer);
        }
        let points = room.decay.points();
        let secs = points.iter().map(|point| point.secs.max(0.05));
        let soonest = secs.fold(f32::MAX, f32::min);
        let rings = (SCATTER_RINGS * middle_of(&room.decay))
            .min(SCATTER_SOONEST * soonest)
            .min(BURST_SECS * size * N as f32)
            .min(SCATTER_MOST);
        // Down to a step there is, so never over what was asked for.
        let longer = (rings / own).log(SCATTER_STEP).floor().max(0.0) as i32;
        (length(longer), longer)
    }

    // What is heard before the room itself: its own first echoes, its
    // walls, or a recording's.
    fn dress(&mut self, room: &Room) {
        let size = room.size.clamp(SIZE.0, SIZE.1);
        let rate = self.rate;
        let nearer = match room.distance.is_finite() {
            true => 1.0 - room.distance.clamp(0.0, 1.0),
            false => 0.0,
        };
        // A room with walls has their echoes near by, and not its own,
        // and one with a recording's has neither.
        let shape = room.shape.filter(|_| !self.echoed);
        let echoes = match shape.is_some() || self.echoed {
            true => 0.0,
            false => NEAR_ECHOES * nearer,
        };
        self.near_want = [echoes, 1.0 - nearer * (1.0 - NEAR_ROOM)];
        let plan = shape.map(|shape| Plan::of(shape, size, 1.0 - nearer));
        self.walls_want = match room.walls.is_finite() {
            true => room.walls.clamp(0.0, MOST_WALLS),
            false => 0.0,
        };
        // Worked out for the walls alone, since it is a good part of what
        // moving a room costs.
        let times = match plan.is_some() {
            true => [1000.0, 6000.0].map(|hz: f32| self.time_at(hz.min(0.4 * rate))),
            false => [0.0; 2],
        };
        self.early
            .set(plan, |hz| if hz < 3000.0 { times[0] } else { times[1] });
        self.breadth.ask(room, rate);
        if self.lines.fresh == 0 {
            self.breadth.reset();
        }
    }

    // The fit seen through to the end, and the last that was asked.
    fn fitted(&mut self) {
        while self.fit.is_on() {
            while !self.fit.step() {}
            self.landed();
        }
    }

    // What the fit came to is what the lines lose from here on.
    fn landed(&mut self) {
        self.abreast.give_back(&mut self.losses);
        let pairs = || self.losses.iter().zip(&self.fit.made);
        let others = pairs().any(|(loss, made)| !loss.is_like(made));
        if others && self.lines.fresh > 0 {
            *self.leaving = *self.losses;
            self.left = 1.0;
        }
        for (loss, made) in self.losses.iter_mut().zip(&self.fit.made) {
            loss.take(made, others);
        }
        self.share_out();
        if let (true, Some((decay, wants))) = (self.again, self.asked) {
            self.again = false;
            // It waits as long as any piece does after the one before: the
            // two together take the most of a small buffer.
            let wait = self.fit.wait;
            self.fit.begin(&decay, self.rate, wants);
            self.fit.wait = wait.max(1);
        }
        // What its walls take goes by how long it rings.
        if let Some(room) = self.set {
            self.dress(&room);
        }
    }

    // A piece of the fit, if it is time for one.
    #[cold]
    fn fits(&mut self) {
        if self.fit.went_on() {
            self.landed();
        }
    }

    /// The seconds the room as it is set takes to fall 60 dB at a
    /// pitch: what its filters really give, for a picture or a test to
    /// be held to.
    pub fn time_at(&self, hz: f32) -> f32 {
        let line = N / 2;
        let turn = 2.0 * PI * (hz as f64 / self.rate as f64).min(0.5);
        let secs = (self.rounds()[line] / self.rate) as f64;
        (-60.0 * secs / self.losses[line].db_of(turn)) as f32
    }

    // How many samples once round the loop is by each line: the line
    // itself and the step that scatters, which is a different delay
    // on each channel and is taken at its middle, since what goes
    // round goes by every channel of it in turn.
    fn rounds(&self) -> [f32; N] {
        let scatter = self.scatter.lines.want.iter().sum::<f32>() / N as f32;
        self.lines.want.map(|line| line + scatter)
    }

    // What the step that scatters delays by is lost in it and not in the
    // lines, as near as can be: each channel of it loses what the slowest
    // of the pitches falls in the time it is longer than the shortest,
    // and every line is given back what that comes to at the middle. So a
    // room that falls alike at every pitch falls as it was asked to
    // whichever way a sound goes round, and not only on average. A line is
    // never given back as much as it loses, so nothing in the loop gains,
    // and what it is on its way from or to makes no difference to that.
    fn share_out(&mut self) {
        let Some(room) = self.set else { return };
        let want = self.scatter.lines.want;
        let middle = want.iter().sum::<f32>() / N as f32;
        let least = want.iter().fold(f32::MAX, |least, line| least.min(*line));
        let slowest = room.decay.points().iter();
        let slowest = slowest.fold(0.05, |most: f32, point| most.max(point.secs));
        let taken = self.losses.iter().map(|loss| -loss.gives);
        let closely = self.losses.iter().map(|loss| loss.closely);
        let taken = taken.fold(f64::MAX, f64::min).max(0.0);
        let taken = (taken * closely.fold(1.0, f64::min)) as f32;
        let most = GIVEN_BACK * taken / (middle - least).max(1.0);
        let a_sample = (60.0 / (slowest * self.rate)).min(most);
        let ratio = |db: f32| 10f32.powf(db / 20.0);
        self.kept_want = want.map(|line| ratio(a_sample * (least - line)));
        let back = ratio(a_sample * (middle - least)) as f64;
        for loss in self.losses.iter_mut() {
            loss.lifted = loss.gain * back;
        }
        if self.lines.fresh == 0 {
            self.kept = self.kept_want;
        }
        self.sharing = self.kept != self.kept_want;
    }

    /// How long the room waits before it begins, in milliseconds, 0 to
    /// `PREDELAY_MS`: the nearest whole sample at the host's rate. At
    /// nought the room is as it is with none, to the last bit. It may
    /// be moved as often as once a block, whatever is sounding: it
    /// fades to the new place, with no click and no bend of pitch.
    /// Apart from `Room` because moving it costs nothing, where
    /// setting a room works out its filters.
    pub fn set_predelay(&mut self, ms: f32) {
        self.predelay.ask(ms);
    }

    /// One sample of the sound in; one of the room out, and nothing
    /// of the sound itself.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (left, right) = self.predelay.next(left, right, self.frozen);
        if self.next.is_none() && self.veil == 1.0 {
            return self.begun(left, right);
        }
        self.veiled(left, right)
    }

    // One room on its way out, or the sound on its way into the next,
    // which would be struck by it if it were there all at once.
    #[cold]
    fn veiled(&mut self, left: f32, right: f32) -> (f32, f32) {
        let step = 1000.0 / (VEIL_MS * self.host_rate);
        let share = |veil: f32| veil * veil * (3.0 - 2.0 * veil);
        if self.next.is_none() {
            // Not before it rings as it is to.
            if self.veil > 0.0 || !self.fit.is_on() {
                self.veil = (self.veil + step).min(1.0);
            }
            let share = share(self.veil);
            return self.begun(left * share, right * share);
        }
        self.veil = (self.veil - step).max(0.0);
        let (l, r) = self.begun(left, right);
        let share = share(self.veil);
        if self.veil == 0.0
            && let Some(room) = self.next.take()
        {
            self.made(&room);
            self.emptied();
        }
        (l * share, r * share)
    }

    // The room from where the sound reaches it, after the predelay.
    #[inline]
    fn begun(&mut self, left: f32, right: f32) -> (f32, f32) {
        if self.halvings == 0 {
            return self.room(left, right);
        }
        let n = 1 << self.halvings;
        let at = self.at;
        self.gathered[0][at] = left;
        self.gathered[1][at] = right;
        let out = (self.given[0][at], self.given[1][at]);
        self.at += 1;
        if self.at == n {
            self.at = 0;
            let (taps, halvings) = (&self.taps, self.halvings);
            let [l, r] = std::array::from_fn(|ch| {
                fall(&mut self.down[ch], taps, halvings, &self.gathered[ch])
            });
            let (l, r) = self.room(l, r);
            for (ch, y) in [l, r].into_iter().enumerate() {
                rise(
                    &mut self.up[ch],
                    &self.taps,
                    self.halvings,
                    y,
                    &mut self.given[ch],
                );
            }
        }
        out
    }

    // What the lines lose while they go from what they lost to something
    // far from it: both at once, and from the one to the other.
    #[cold]
    fn crossed(&mut self, back: &mut [f32; N]) {
        self.left = (self.left - 1000.0 / (CROSS_MS * self.rate)).max(0.0);
        let share = self.left * self.left * (3.0 - 2.0 * self.left);
        for (i, heard) in back.iter_mut().enumerate() {
            let (was, is) = (self.leaving[i].next(*heard), self.losses[i].next(*heard));
            *heard = is + (was - is) * share;
        }
    }

    // One sample of the room at its own rate.
    #[inline]
    fn room(&mut self, left: f32, right: f32) -> (f32, f32) {
        // Not while the last is still on its way in.
        if self.fit.is_on() && (self.left == 0.0 || self.frozen) {
            self.fits();
        }
        // The sound goes into every channel, left and right by turns.
        let (left, right) = match self.frozen {
            true => (0.0, 0.0),
            false => (left, right),
        };
        let (left, right) = self.taken_in(left, right);
        let walls = self.off_the_walls(left, right);
        let [left, right] = match self.echoes {
            Some(_) => self.tone.next([left, right]),
            None => [left, right],
        };
        if !self.mixed && !self.frozen {
            for (now, want) in self.stays.iter_mut().zip(self.stays_want) {
                *now = nearer_by(*now, want, NEAR_EASE);
            }
            self.mix();
        }
        let mut x: [f32; N] = std::array::from_fn(|i| if i % 2 == 0 { left } else { right });
        let mut first = (0.0, 0.0);
        for (k, step) in self.steps[..self.make.steps].iter_mut().enumerate() {
            step.lines.write(&x);
            step.lines.glide();
            let y = step.lines.read_all(0);
            x = std::array::from_fn(|i| y[step.from[i]] * step.turned[i]);
            match self.even {
                true => hadamard(&mut x),
                false => part_mix(&mut x, self.stays[0], self.goes[0]),
            }
            if k == ECHOES_AFTER {
                first = sides(&x);
            }
        }
        // A plate has no first echoes: what is spread is heard as it
        // comes.
        let mut at_once = (0.0, 0.0);
        if self.make.steel {
            x = self.steel.next(x);
        }
        if let Some(swell) = &mut self.swell {
            x = swell.next(x, self.frozen);
        }
        if self.make.steel {
            let (left, right) = sides(&x);
            at_once = (left * FIRST_PASS, right * FIRST_PASS);
            first = at_once;
        }
        // Round the loop: what each line gave a length ago, less its
        // loss, mixed, and back in with the diffused sound.
        self.lines.glide();
        let mut back = self.lines.read_all(1);
        if self.wander > 0.0 {
            // The wandering lines are read a little further back, by
            // an amount that swings slowly. The swing is two arcs for
            // a sine: near enough for a wander, and no sine to work
            // out four times a sample. Between two samples the line
            // is read through an allpass, which delays by a part of
            // a sample and loses nothing at any pitch: a curve drawn
            // through the samples dulls the top a little each time
            // round, which over a long tail is a faster fall up there
            // than was asked, and a frozen room that fades.
            let wander = self.make.wander;
            let reach = self.wander * wander.ms * 0.001 * self.rate;
            for k in 0..wander.lines {
                let i = k * (N / wander.lines);
                self.turn[k] += self.pace[k];
                self.turn[k] -= self.turn[k].floor();
                let x = 2.0 * self.turn[k] - 1.0;
                let swing = -4.0 * x * (1.0 - x.abs());
                let back_by = self.lines.len[i] - 1.0 + (1.0 + swing) * reach;
                if wander.jumps {
                    back[i] = self.lines.tap(i, (back_by + 0.5) as usize);
                    continue;
                }
                // A whole number of samples and a part from a half to
                // one and a half, where the allpass is at its best.
                let whole = (back_by - 0.5) as usize;
                let part = back_by - whole as f32;
                let eta = (1.0 - part) / (1.0 + part);
                let (newer, older) = (self.lines.tap(i, whole), self.lines.tap(i, whole + 1));
                let out = eta * (newer - self.passed[k]) + older;
                self.passed[k] = out;
                back[i] = out;
            }
        }
        if !self.frozen {
            match self.left > 0.0 {
                true => self.crossed(&mut back),
                false => {
                    if !self.abreast.on {
                        self.abreast.take(&self.losses);
                    }
                    self.abreast.next(&mut back);
                }
            }
        }
        let (out_l, out_r) = sides(&back);
        // The mix that scatters: each channel mostly back to itself,
        // then one step like the diffuser's, so what goes round is
        // spread in time as well as across the lines.
        householder(&mut back);
        if self.into != self.into_want {
            for (now, want) in self.into.iter_mut().zip(self.into_want) {
                *now = nearer_by(*now, want, KEPT_EASE);
            }
        }
        let [into_lines, into_scatter] = self.into;
        if into_scatter > 0.0 {
            for (back, x) in back.iter_mut().zip(&x) {
                *back += into_scatter * x;
            }
        }
        self.scatter.lines.write(&back);
        self.scatter.lines.glide();
        let mut y = match self.scatter.lines.left > 0.0 {
            true => self
                .scatter
                .lines
                .read_faded(1000.0 / (REFIT_MS * self.rate)),
            false => self.scatter.lines.read_all(0),
        };
        if self.sharing {
            self.sharing = self.kept != self.kept_want;
            for (now, want) in self.kept.iter_mut().zip(self.kept_want) {
                *now = nearer_by(*now, want, KEPT_EASE);
            }
        }
        if !self.frozen {
            for (y, kept) in y.iter_mut().zip(self.kept) {
                *y *= kept;
            }
        }
        back = std::array::from_fn(|i| y[self.scatter.from[i]] * self.scatter.turned[i]);
        match self.even {
            true => hadamard(&mut back),
            false => part_mix(&mut back, self.stays[1], self.goes[1]),
        }
        let fed: [f32; N] = std::array::from_fn(|i| into_lines * x[i] + back[i]);
        self.lines.write(&fed);
        // What comes out is the loop's lines, half to each side. The
        // diffused sound reaches them at once, so the room starts as
        // the diffuser's spread and carries on as the loop.
        let level = (2.0 / N as f32).sqrt();
        if self.near != self.near_want {
            for (now, want) in self.near.iter_mut().zip(self.near_want) {
                *now = nearer(*now, want);
            }
        }
        // Far off there is the room alone, and it is what it is to
        // the last bit.
        let [echoes, room] = self.near;
        if echoes == 0.0 && room == 1.0 && !self.is_dressed() {
            let (l, r) = (out_l * level, out_r * level);
            return match self.breadth.is_on() {
                true => self.breadth.next(l, r),
                false => (l, r),
            };
        }
        let out = [
            (out_l, at_once.0, first.0, walls[0]),
            (out_r, at_once.1, first.1, walls[1]),
        ];
        // A recording's echoes are as wide as they were, and walls of ours
        // as the room is.
        let (own, theirs) = match self.has_echoes() {
            true => (0.0, 1.0),
            false => (1.0, 0.0),
        };
        let mut out = out.map(|(out, at_once, first, wall)| {
            ((out + at_once) * room + first * echoes) * level + wall * own
        });
        if self.breadth.is_on() {
            out = self.breadth.next(out[0], out[1]).into();
        }
        let [l, r] = std::array::from_fn(|ch| {
            let y = out[ch] + walls[ch] * theirs;
            if self.make.words { worded(y) } else { y }
        });
        (l, r)
    }

    // Whether there is more to what comes out than the loop.
    #[inline]
    fn is_dressed(&self) -> bool {
        self.make.steel || self.make.words || self.early.is_on() || self.has_echoes()
    }

    // The sound as this make of room takes it in.
    #[inline]
    fn taken_in(&mut self, left: f32, right: f32) -> (f32, f32) {
        let mut x = [left, right];
        if self.make.top.is_some() {
            for (x, top) in x.iter_mut().zip(&mut self.tops) {
                *x = top.iter_mut().fold(*x, |x, one| one.next(x).low);
            }
        }
        if self.make.words {
            x = x.map(worded);
        }
        (x[0], x[1])
    }

    #[inline]
    fn has_echoes(&self) -> bool {
        self.echoes.as_ref().is_some_and(|echoes| echoes.is_on())
    }

    // What comes back from the walls, where it has any, or from those of
    // a recorded room.
    #[inline]
    fn off_the_walls(&mut self, left: f32, right: f32) -> [f32; 2] {
        let (walled, echoed) = (self.early.is_on(), self.has_echoes());
        if (walled || echoed) && self.walls != self.walls_want {
            self.walls = nearer(self.walls, self.walls_want);
        }
        let level = self.walls;
        let walls = match walled {
            true => self.early.next(left, right).map(|x| x * level),
            // Kept all the same: walls that are put up while the sound
            // goes on have heard what came before.
            false => {
                self.early.hear(left, right);
                [0.0; 2]
            }
        };
        match &mut self.echoes {
            Some(echoes) if echoed => {
                let back = echoes.next(left, right);
                std::array::from_fn(|ch| walls[ch] + back[ch] * level)
            }
            _ => walls,
        }
    }
}

// How often a room of this make halves the host's rate, and what that
// leaves it.
fn halved(host_rate: f32, most: usize, make: &Make) -> (usize, f32) {
    // One that is kept to a low rate is, in a render too.
    let most = match make.highest < HIGHEST_OWN_RATE {
        true => MOST_HALVINGS,
        false => most,
    };
    let (mut halvings, mut rate) = (0, host_rate);
    while rate > make.highest && halvings < most {
        rate *= 0.5;
        halvings += 1;
    }
    (halvings, rate)
}

// Eight channels as two sides: half to each, some turned over.
#[inline]
fn sides(x: &[f32; N]) -> (f32, f32) {
    let (mut left, mut right) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let sign = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
        match i % 2 {
            0 => left += v * sign,
            _ => right += v * sign,
        }
    }
    (left, right)
}

/// How a room is kept out of the way of what is played in it: turned
/// down while that sounds, and shut some time after it stops. A sound
/// has stopped when it is 20 dB under what it has just been, so a
/// quiet take and a loud one are treated alike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Way {
    /// How far the room is turned down while the sound is there, in dB,
    /// 0 to `DUCK_DB`.
    pub duck_db: f32,
    /// How long the room takes to come back once the sound has
    /// stopped, in ms.
    pub back_ms: f32,
    /// How long after the sound has stopped the room is shut, in ms:
    /// nought for never.
    pub gate_ms: f32,
}

impl Default for Way {
    fn default() -> Self {
        Self {
            duck_db: 0.0,
            back_ms: 250.0,
            gate_ms: 0.0,
        }
    }
}

/// The most a room is turned down under the sound.
pub const DUCK_DB: f32 = 24.0;
// How soon the room is turned down, how soon a gate shuts and how
// soon it opens, in ms.
const DUCKS_MS: f32 = 10.0;
const SHUTS_MS: f32 = 30.0;
const OPENS_MS: f32 = 1.0;
// How long a level is taken over, in ms. The sound's own is held up a
// while, so that a low note is not taken for one that stops at every
// turn of its wave.
const LEVEL_MS: f32 = 15.0;
// How fast what the sound has been is forgotten, in dB a second: as
// fast as a struck string dies, so that one ringing on is still there.
// And how far under it a sound is when it is half gone, as a power.
const FORGETS: f32 = 30.0;
const GONE: f32 = 0.01;
// A dB as a power of e.
const DB: f32 = std::f32::consts::LN_10 / 20.0;
// Under this there is no sound.
const NOTHING: f32 = 1e-9;

/// A gain for a room, a sample at a time, from what is played in it.
#[derive(Debug, Clone)]
pub struct MakeWay {
    rate: f32,
    way: Way,
    level: f32,
    ducks: f32,
    backs: f32,
    shuts: f32,
    opens: f32,
    forgets: f32,
    sound: f32,
    // The most the sound has just been.
    been: f32,
    down: f32,
    open: f32,
    // Samples since the sound was last there.
    since: f32,
}

impl MakeWay {
    pub fn new(rate: f32) -> Self {
        let share = |ms: f32| 1.0 - (-1.0 / (ms.max(0.1) * 0.001 * rate)).exp();
        let mut out = Self {
            rate,
            way: Way::default(),
            level: share(LEVEL_MS),
            ducks: share(DUCKS_MS),
            backs: 0.0,
            shuts: share(SHUTS_MS),
            opens: share(OPENS_MS),
            forgets: 10f32.powf(-0.1 * FORGETS / rate),
            sound: 0.0,
            been: 0.0,
            down: 0.0,
            open: 1.0,
            since: 0.0,
        };
        out.settle();
        out
    }

    fn settle(&mut self) {
        let ms = self.way.back_ms.clamp(10.0, 5000.0);
        self.backs = 1.0 - (-1.0 / (ms * 0.001 * self.rate)).exp();
    }

    pub fn set(&mut self, way: Way) {
        if way != self.way {
            self.way = way;
            self.settle();
        }
    }

    pub fn reset(&mut self) {
        (self.sound, self.been) = (0.0, 0.0);
        (self.down, self.open, self.since) = (0.0, 1.0, 0.0);
    }

    /// What the room is to be turned by, from a sample of the sound.
    /// With nothing asked it is one, exactly.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> f32 {
        let sound = left * left + right * right;
        // Up at once and down slowly.
        self.sound += (sound - self.sound) * self.level;
        self.sound = self.sound.max(sound * 0.5);
        self.been = (self.been * self.forgets).max(self.sound);
        let Way {
            duck_db, gate_ms, ..
        } = self.way;
        if duck_db <= 0.0 && gate_ms <= 0.0 && self.down == 0.0 && self.open == 1.0 {
            self.since = 0.0;
            return 1.0;
        }
        // How much the sound is there, nought to one.
        let there = self.sound / (self.sound + self.been * GONE + NOTHING);
        let want = duck_db.clamp(0.0, DUCK_DB) * there;
        let pace = match want > self.down {
            true => self.ducks,
            false => self.backs,
        };
        self.down += (want - self.down) * pace;
        if want == 0.0 && self.down < 1e-4 {
            self.down = 0.0;
        }
        self.since = match there > 0.5 {
            true => 0.0,
            false => (self.since + 1.0).min(1e9),
        };
        let shut = gate_ms > 0.0 && self.since > gate_ms * 0.001 * self.rate;
        let (to, pace) = match shut {
            true => (0.0, self.shuts),
            false => (1.0, self.opens),
        };
        self.open += (to - self.open) * pace;
        if (to - self.open).abs() < 1e-5 {
            self.open = to;
        }
        (-self.down * DB).exp() * self.open
    }
}

// How many of the host's samples later the filters down and up again
// make a room: the middle of each, both ways, at the rate it runs at,
// and as many as are gathered for one of the room's.
fn waits(taps: &[Taps; MOST_HALVINGS], halvings: usize) -> usize {
    if halvings == 0 {
        return 0;
    }
    let filters: usize = (0..halvings)
        .map(|k| (2 * (2 * taps[k].m + 1)) << (halvings - 1 - k))
        .sum();
    filters + (1 << halvings)
}

// The host's samples down to one at the room's rate: a half-band a
// halving, the one nearest the host's rate first.
#[inline]
fn fall(
    halves: &mut [Half; MOST_HALVINGS],
    taps: &[Taps; MOST_HALVINGS],
    halvings: usize,
    x: &[f32],
) -> f32 {
    let mut now = [0.0; 1 << MOST_HALVINGS];
    let many = 1 << halvings;
    now[..many].copy_from_slice(&x[..many]);
    for k in (0..halvings).rev() {
        for i in 0..1 << k {
            now[i] = halves[k].fall(&taps[k], now[2 * i], now[2 * i + 1]);
        }
    }
    now[0]
}

// One of the room's samples back up to as many as it stands for at
// the host's rate.
#[inline]
fn rise(
    halves: &mut [Half; MOST_HALVINGS],
    taps: &[Taps; MOST_HALVINGS],
    halvings: usize,
    y: f32,
    into: &mut [f32; 1 << MOST_HALVINGS],
) {
    into[0] = y;
    for k in 0..halvings {
        let now = *into;
        for i in 0..1 << k {
            (into[2 * i], into[2 * i + 1]) = halves[k].rise(&taps[k], now[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // What a room gives back for a click on both sides.
    fn rung(rate: f32, room: &Room, secs: f32) -> (Vec<f32>, Vec<f32>) {
        rung_in(Reverb::new(rate), rate, room, secs)
    }

    fn rung_in(mut reverb: Reverb, rate: f32, room: &Room, secs: f32) -> (Vec<f32>, Vec<f32>) {
        reverb.set(room);
        reverb.reset();
        (0..(rate * secs) as usize)
            .map(|i| {
                reverb.next(
                    if i == 0 { 1.0 } else { 0.0 },
                    if i == 0 { 1.0 } else { 0.0 },
                )
            })
            .unzip()
    }

    // How strong a sound is round one pitch, moment by moment: about
    // an octave of it. Wide, so that it holds enough of the room's
    // own pitches to fall smoothly, and rings for next to no time.
    fn band(sound: &[f32], rate: f32, hz: f32) -> Vec<f64> {
        let mut filters = [crate::Svf::new(rate); 4];
        filters.iter_mut().for_each(|f| f.set(hz, 1.0));
        sound
            .iter()
            .map(|x| (filters.iter_mut().fold(*x, |x, f| f.next(x).band) as f64).powi(2))
            .collect()
    }

    // Seconds to fall 60 dB, by Schroeder's way: the energy still to
    // come at each moment, and the slope of its fall from 5 to 35 dB
    // under where it starts.
    fn t60(power: &[f64], rate: f32) -> f32 {
        let mut left = 0.0f64;
        let to_come: Vec<f64> = power
            .iter()
            .rev()
            .map(|p| {
                left += p;
                left
            })
            .collect();
        let db = |i: usize| 10.0 * (to_come[power.len() - 1 - i] / left).log10();
        let at = |under: f64| {
            (0..power.len())
                .find(|i| db(*i) <= -under)
                .unwrap_or(power.len() - 1)
        };
        let (from, to) = (at(5.0), at(35.0));
        (to - from) as f32 / rate * 2.0
    }

    // How like noise a stretch is: the share of its samples further
    // from nought than its own spread, against what noise has (Abel
    // and Huang, 2006). Under 0.3 is echoes, over 0.7 is smooth.
    fn density(stretch: &[f32]) -> f32 {
        let spread = (stretch.iter().map(|x| x * x).sum::<f32>() / stretch.len() as f32).sqrt();
        let outside = stretch.iter().filter(|x| x.abs() > spread).count() as f32;
        outside / stretch.len() as f32 / 0.3173
    }

    // Rooms with unlike times, none more than four to one from its
    // neighbour: a hall, one time for all, a dark one, a bright one
    // with a boomy bottom, and a zigzag.
    const ROOMS: [[f32; BANDS]; 5] = [
        [2.4, 2.2, 2.0, 1.5, 0.8],
        [1.0, 1.0, 1.0, 1.0, 1.0],
        [4.0, 3.0, 1.5, 0.6, 0.3],
        [5.0, 1.6, 1.2, 1.4, 1.2],
        [1.0, 2.5, 0.9, 2.2, 0.8],
    ];

    fn both(at: [f32; BANDS], secs: [f32; BANDS]) -> [(f32, f32); BANDS] {
        std::array::from_fn(|k| (at[k], secs[k]))
    }

    // The time every line of a room set to `points` gives at `hz`,
    // the least and the most of the eight.
    fn times(rate: f32, size: f32, points: &[Point], hz: f32) -> (f64, f64) {
        let mut reverb = Reverb::new(rate);
        reverb.set(&Room {
            decay: Decay::of(points),
            size,
            ..Room::default()
        });
        let own = reverb.rate;
        reverb
            .rounds()
            .iter()
            .zip(reverb.losses.iter())
            .map(|(want, loss)| -60.0 * (want / own) as f64 / loss.db_of(turn(hz as f64, own)))
            .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
    }

    fn point(hz: f32, secs: f32) -> Point {
        Point {
            hz,
            secs,
            wide: 0.0,
            stands: Stands::Bell,
        }
    }

    fn turn(hz: f64, rate: f32) -> f64 {
        std::f64::consts::TAU * hz.min(rate as f64 * 0.4) / rate as f64
    }

    #[test]
    fn the_next_fit_waits_its_turn_when_a_room_goes_on_being_moved() {
        // The end of one and the beginning of the next are among the
        // dearest of its pieces: never both in the smallest buffer.
        let mut reverb = Reverb::new(96_000.0);
        let room = |secs: f32| {
            let points: Vec<Point> = (0..MOST)
                .map(|k| Point {
                    stands: Stands::Shelf,
                    ..point(30.0 * 2f32.powf(k as f32), if k == 3 { secs } else { 0.6 })
                })
                .collect();
            Room {
                decay: Decay::of(&points),
                ..Room::default()
            }
        };
        reverb.set(&room(0.3));
        reverb.next(0.1, 0.1);
        let (mut ended, mut turn) = (0, 0.0);
        while ended < 20 {
            turn += 0.01;
            reverb.set(&room(0.3 + 0.2 * f32::sin(turn)));
            let was = reverb.fit.next;
            reverb.next(0.1, 0.1);
            // Another try at the same room is neither.
            let fit = &reverb.fit;
            let begun = fit.way == 0 && fit.eased.is_none();
            if was == Next::Try && fit.next == Next::Places && begun {
                ended += 1;
                // One that ended with its shelves as bells had no steps to be
                // gone over closely, and was no dearer than any other piece.
                let least = if fit.at.two > 0 { 32 } else { 16 };
                assert!(fit.wait >= least, "{} samples on", fit.wait);
            }
        }
    }

    #[test]
    fn every_line_falls_at_the_rate_asked_at_the_five_pitches() {
        // The loop loses nothing but what its lines' filters take, so
        // the room falls as they do: each line's loss a second, at
        // each of the five pitches, is the time asked there to within
        // a fiftieth, at every rate.
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for (k, decay) in ROOMS.into_iter().enumerate() {
                // The unlike rooms at up to an ordinary size: a
                // large room's lines are longer than their shortest
                // times, which no filter of this kind can meet.
                let sizes: &[f32] = if k < 2 {
                    &[0.25, 1.0, 2.0]
                } else {
                    &[0.25, 0.7]
                };
                for &size in sizes {
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        decay: decay.into(),
                        size,
                        ..Room::default()
                    });
                    // The lines run at the room's own rate, which
                    // above 64 kHz is a half or a quarter of the
                    // host's.
                    let own = reverb.rate;
                    for (want, loss) in reverb.rounds().iter().zip(reverb.losses.iter()) {
                        let secs = (want / own) as f64;
                        for (hz, want) in DECAY_AT.iter().zip(decay) {
                            let got = -60.0 * secs / loss.db_of(turn(*hz as f64, own));
                            assert!(
                                (got / want as f64 - 1.0).abs() < 0.02,
                                "{rate}, {decay:?}, size {size}: {got} s at {hz} Hz"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn between_the_five_the_time_runs_smoothly_from_one_to_the_next() {
        // Between two of the five pitches the time is between their
        // two times, give or take a tenth: no bump or dip of the
        // filters' own. Measured on a line of middling length.
        for decay in ROOMS {
            let mut reverb = Reverb::new(RATE);
            reverb.set(&Room {
                decay: decay.into(),
                ..Room::default()
            });
            let loss = &reverb.losses[N / 2];
            let secs = (reverb.rounds()[N / 2] / RATE) as f64;
            for band in 0..BANDS - 1 {
                let (lo, hi) = (
                    decay[band].min(decay[band + 1]),
                    decay[band].max(decay[band + 1]),
                );
                for step in 1..8 {
                    let hz = DECAY_AT[band] as f64 * 4f64.powf(step as f64 / 8.0);
                    let got = -60.0 * secs / loss.db_of(turn(hz, RATE));
                    assert!(
                        got > lo as f64 * 0.9 && got < hi as f64 * 1.1,
                        "{decay:?} at {hz:.0} Hz: {got} s, between {lo} and {hi}"
                    );
                }
            }
        }
    }

    #[test]
    fn between_the_five_every_line_still_falls_at_one_rate() {
        // What makes a room ring is one line holding a pitch longer
        // than the rest. At every pitch from 30 Hz to 18 kHz the
        // fastest and the slowest of the eight are within a
        // twentieth of each other, about what an ear can tell, for a
        // hall or one time for all, and within a twelfth for rooms
        // whose times are as unlike as these others.
        for (k, decay) in ROOMS.into_iter().enumerate() {
            let within = if k < 2 { 0.95 } else { 0.92 };
            let mut reverb = Reverb::new(RATE);
            reverb.set(&Room {
                decay: decay.into(),
                ..Room::default()
            });
            for step in 0..=60 {
                let hz = 30.0 * 600f64.powf(step as f64 / 60.0);
                let rates: Vec<f64> = reverb
                    .rounds()
                    .iter()
                    .zip(reverb.losses.iter())
                    .map(|(want, loss)| loss.db_of(turn(hz, RATE)) / *want as f64)
                    .collect();
                let (least, most) = rates
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(*r), b.max(*r)));
                assert!(
                    most / least > within,
                    "{decay:?} at {hz:.0} Hz: {least} to {most}"
                );
            }
        }
    }

    #[test]
    fn the_room_as_heard_falls_in_the_time_asked() {
        // The same, measured from what comes out: an octave round
        // each pitch, both sides. One time for every pitch is met
        // within a twentieth. With unlike times an octave takes in
        // pitches that fall faster and slower than its middle, so the
        // measure itself is only good to a sixth or so.
        let rooms = [(ROOMS[1], 0.05), (ROOMS[0], 0.17), (ROOMS[2], 0.17)];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (decay, within) in rooms {
                let room = Room {
                    decay: decay.into(),
                    wander: 0.0,
                    ..Room::default()
                };
                let longest = decay.iter().fold(0.0f32, |a, b| a.max(*b));
                let (left, right) = rung(rate, &room, longest * 1.6);
                for (hz, want) in DECAY_AT.iter().zip(decay).take(4) {
                    let got = (t60(&band(&left, rate, *hz), rate)
                        + t60(&band(&right, rate, *hz), rate))
                        / 2.0;
                    assert!(
                        (got / want - 1.0).abs() < within,
                        "{rate}, {decay:?}: {got} s at {hz} Hz, asked {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_time_holds_at_every_size_and_with_the_lines_wandering() {
        for (size, wander) in [(0.25, 0.0), (0.5, 1.0), (1.0, 1.0), (2.0, 0.0), (2.0, 1.0)] {
            let room = Room {
                size,
                wander,
                decay: [2.0; BANDS].into(),
                ..Room::default()
            };
            let (left, _) = rung(RATE, &room, 3.5);
            let got = t60(&band(&left, RATE, 1000.0), RATE);
            assert!(
                (got / 2.0 - 1.0).abs() < 0.05,
                "size {size}, wander {wander}: {got}"
            );
        }
    }

    #[test]
    fn the_room_is_smooth_within_a_tenth_of_a_second_and_stays_so() {
        // Stretches of 20 ms. A room of echoes reads under 0.3.
        for size in [0.25, 1.0, 2.0] {
            let room = Room {
                size,
                ..Room::default()
            };
            let (left, _) = rung(RATE, &room, 1.0);
            let hop = (RATE * 0.02) as usize;
            let smooth = |from_ms: f32| {
                let from = (RATE * from_ms / 1000.0) as usize;
                left[from..]
                    .chunks_exact(hop)
                    .map(density)
                    .fold(f32::MAX, f32::min)
            };
            let by = 100.0 * size.max(0.5);
            assert!(smooth(by) > 0.7, "size {size}: {} from {by} ms", smooth(by));
        }
    }

    #[test]
    fn no_pitch_outlasts_the_rest() {
        // With one decay for every pitch, the room late on has the
        // colour it had early: in thirds of an octave, the late part
        // against the early part is the same fall everywhere, to
        // within a few dB. A ring is a band that falls less.
        let room = Room {
            decay: [2.0; BANDS].into(),
            ..Room::default()
        };
        for wander in [0.0, 0.5] {
            let (left, _) = rung(RATE, &Room { wander, ..room }, 2.2);
            let n = RATE as usize;
            let falls: Vec<f32> = (0..24)
                .map(|k| {
                    let heard = band(&left, RATE, 100.0 * 2f32.powf(k as f32 / 3.6));
                    let power = |from: usize| -> f64 { heard[from..from + n / 2].iter().sum() };
                    (10.0 * (power(n * 3 / 2) / power(n / 4)).log10()) as f32
                })
                .collect();
            let mean = falls.iter().sum::<f32>() / falls.len() as f32;
            let off = falls.iter().map(|f| (f - mean).abs()).fold(0.0, f32::max);
            // 1.25 s at 2 s to 60 dB is 37.5 dB.
            assert!((mean + 37.5).abs() < 2.5, "wander {wander}: fell {mean} dB");
            assert!(
                off < 3.0,
                "wander {wander}: a band is {off} dB off: {falls:?}"
            );
        }
    }

    // How unevenly a stretch of sound holds its pitches, 300 Hz to
    // 3 kHz: the spread, in dB, of each Hz or less of it against the
    // third of an octave round it. Noise, which a real hall is once it
    // is dense, has 5.6 dB. A sound that is a few pitches has more.
    fn unevenness(sound: &[f32], rate: f32) -> f64 {
        const SIZE: usize = 1 << 17;
        let fft = crate::bands::Fft::new(SIZE);
        let (mut re, mut im) = (vec![0.0; SIZE], vec![0.0; SIZE]);
        let n = sound.len().min(SIZE);
        for (i, x) in sound[..n].iter().enumerate() {
            let fade = (PI * (i as f64 + 0.5) / n as f64).sin().powi(2);
            re[i] = *x as f64 * fade;
        }
        fft.run(&mut re, &mut im, false);
        let at = |hz: f64| (hz * SIZE as f64 / rate as f64) as usize;
        let power: Vec<f64> = (0..at(4000.0))
            .map(|k| re[k].powi(2) + im[k].powi(2))
            .collect();
        let mut so_far = vec![0.0];
        for p in &power {
            so_far.push(so_far[so_far.len() - 1] + p);
        }
        let over: Vec<f64> = (at(300.0)..at(3000.0))
            .map(|k| {
                let (from, to) = (k * 8 / 9, k * 9 / 8);
                let round = (so_far[to] - so_far[from]) / (to - from) as f64;
                10.0 * (power[k] / round).log10()
            })
            .collect();
        let mean = over.iter().sum::<f64>() / over.len() as f64;
        let square = over.iter().map(|x| (x - mean).powi(2)).sum::<f64>();
        (square / over.len() as f64).sqrt()
    }

    #[test]
    fn a_small_room_or_a_long_tail_is_not_a_few_pitches() {
        // What falls is brought back up, so that all of the tail has its
        // say and not only its start.
        let risen = |sound: &[f32], secs: f32| -> Vec<f32> {
            let up = |i: usize| 10f32.powf(3.0 * i as f32 / (RATE * secs));
            let from = (RATE * 0.2) as usize;
            sound[from..]
                .iter()
                .enumerate()
                .map(|(i, x)| x * up(i))
                .collect()
        };
        let mut scatter = Scatter(17);
        let noise: Vec<f32> = (0..(RATE * 2.0) as usize)
            .map(|_| (0..12).map(|_| scatter.next()).sum::<f32>() - 6.0)
            .collect();
        let noise = unevenness(&noise, RATE);
        assert!((noise - 5.6).abs() < 0.2, "noise: {noise}");
        for (size, secs, most) in [
            (0.25, 2.0, 7.9),
            (0.35, 2.0, 7.8),
            (0.5, 2.0, 7.2),
            (1.0, 2.0, 6.7),
            (0.25, 5.0, 7.4),
            (0.5, 5.0, 6.9),
            (1.0, 5.0, 6.4),
            (1.0, 10.0, 6.4),
        ] {
            let room = Room {
                size,
                decay: [secs; BANDS].into(),
                ..Room::default()
            };
            let (left, right) = rung(RATE, &room, 3.0);
            let got = (unevenness(&risen(&left, secs), RATE)
                + unevenness(&risen(&right, secs), RATE))
                / 2.0;
            println!("size {size}, {secs} s: {got:.2} dB, most {most}");
            assert!(
                got < most,
                "size {size}, {secs} s: {got} dB, where noise is {noise}"
            );
        }
    }

    #[test]
    fn the_two_sides_of_the_room_are_not_alike() {
        let (left, right) = rung(RATE, &Room::default(), 1.5);
        let from = (RATE * 0.1) as usize;
        let dot = |a: &[f32], b: &[f32]| {
            a[from..]
                .iter()
                .zip(&b[from..])
                .map(|(x, y)| x * y)
                .sum::<f32>()
        };
        let alike = dot(&left, &right) / (dot(&left, &left) * dot(&right, &right)).sqrt();
        assert!(alike.abs() < 0.1, "{alike}");
        // And as loud as each other, within a dB.
        let balance = 10.0 * (dot(&left, &left) / dot(&right, &right)).log10();
        assert!(balance.abs() < 1.0, "{balance} dB");
    }

    #[test]
    fn frozen_the_room_loses_nothing_and_takes_nothing_in() {
        let mut reverb = Reverb::new(RATE);
        let mut room = Room {
            wander: 0.0,
            ..Room::default()
        };
        reverb.set(&room);
        let mut scatter = Scatter(7);
        for _ in 0..(RATE * 0.5) as usize {
            let x = scatter.next() - 0.5;
            reverb.next(x, -x);
        }
        room.frozen = true;
        reverb.set(&room);
        let mut power = |secs: f32, loud: f32| {
            (0..(RATE * secs) as usize)
                .map(|_| {
                    let (l, r) = reverb.next(loud, loud);
                    (l * l + r * r) as f64
                })
                .sum::<f64>()
                / (RATE * secs) as f64
        };
        // A loud sound put in while it is frozen changes nothing.
        let first = power(2.0, 0.0);
        let _ = power(26.0, 1.0);
        let last = power(2.0, 0.0);
        let change = 10.0 * (last / first).log10();
        assert!(
            first > 1e-6 && change.abs() < 0.2,
            "{change} dB after half a minute"
        );
    }

    #[test]
    fn a_change_of_size_is_a_glide_with_no_click() {
        let mut reverb = Reverb::new(RATE);
        let mut room = Room::default();
        let mut biggest = 0.0f32;
        let mut last = 0.0f32;
        for i in 0..(RATE * 2.0) as usize {
            if i == RATE as usize {
                room.size = 1.7;
                reverb.set(&room);
            }
            let x = (i as f32 * 0.02).sin() * 0.25;
            let (l, _) = reverb.next(x, x);
            assert!(l.is_finite());
            if i > RATE as usize - 100 {
                biggest = biggest.max((l - last).abs());
            }
            last = l;
        }
        assert!(biggest < 0.2, "a step of {biggest}");
    }

    #[test]
    fn silence_in_is_silence_out_and_the_longest_room_does_not_grow() {
        let mut reverb = Reverb::new(RATE);
        assert_eq!(reverb.next(0.0, 0.0), (0.0, 0.0));
        reverb.set(&Room {
            decay: [60.0; BANDS].into(),
            size: 2.0,
            wander: 1.0,
            ..Room::default()
        });
        let mut scatter = Scatter(3);
        let mut loudest = 0.0f32;
        for _ in 0..(RATE * 20.0) as usize {
            let x = scatter.next() - 0.5;
            let (l, r) = reverb.next(x, x);
            loudest = loudest.max(l.abs()).max(r.abs());
        }
        assert!(loudest.is_finite() && loudest < 40.0, "{loudest}");
    }

    #[test]
    fn above_64_khz_the_room_runs_at_half_the_rate_and_sounds_the_same() {
        // Measured from what comes out, as above: at 88.2 and 96 kHz
        // (a half) and 192 kHz (a quarter) the room falls in the time
        // asked at each pitch, its level is that at the rate it runs
        // at within a decibel, it starts at most a millisecond and a
        // half later than it does there (the filters' own delay, heard
        // as a touch more pre-delay), and next to nothing comes out
        // over 34 kHz.
        let room = Room {
            decay: ROOMS[1].into(),
            wander: 0.0,
            ..Room::default()
        };
        // How much of the room is round 1 kHz. A click has as much
        // there at any rate once counted per second; a click at a
        // high rate carries more over 24 kHz as well, which the room
        // does not.
        let level =
            |x: &[f32], rate: f32| (band(x, rate, 1000.0).iter().sum::<f64>() * rate as f64).sqrt();
        // When the first twentieth of its energy has come out.
        let onset = |x: &[f32], rate: f32| {
            let all: f32 = x.iter().map(|s| s * s).sum();
            let mut so_far = 0.0;
            x.iter()
                .position(|s| {
                    so_far += s * s;
                    so_far > all * 0.05
                })
                .unwrap_or(0) as f32
                / rate
        };
        for (rate, own) in [
            (88_200.0, 44_100.0),
            (96_000.0, 48_000.0),
            (192_000.0, 48_000.0),
        ] {
            let (plain, _) = rung(own, &room, 1.6);
            let plain_level = level(&plain, own);
            let (left, right) = rung(rate, &room, 1.6);
            for (hz, want) in DECAY_AT.iter().zip(ROOMS[1]).take(4) {
                let got = (t60(&band(&left, rate, *hz), rate)
                    + t60(&band(&right, rate, *hz), rate))
                    / 2.0;
                assert!(
                    (got / want - 1.0).abs() < 0.05,
                    "{rate}: {got} s at {hz} Hz, asked {want}"
                );
            }
            let db = 20.0 * (level(&left, rate) / plain_level).log10();
            assert!(db.abs() < 1.0, "{rate}: {db} dB from {own}");
            let late = onset(&left, rate) - onset(&plain, own);
            assert!(
                (0.0..0.0015).contains(&late),
                "{rate}: starts {late} s later"
            );
            // Over 34 kHz, through eight high-passes: what is left of
            // the click's own top, which the room never carries.
            let mut highs = [crate::Svf::new(rate); 8];
            highs.iter_mut().for_each(|f| f.set(34_000.0, 0.707));
            let high: f64 = left
                .iter()
                .map(|x| (highs.iter_mut().fold(*x, |x, f| f.next(x).high) as f64).powi(2))
                .sum();
            let all: f64 = left.iter().map(|s| (*s as f64).powi(2)).sum();
            let over = 10.0 * (high / all).log10();
            assert!(over < -60.0, "{rate}: {over} dB over 34 kHz");
        }
    }

    #[test]
    fn rendering_the_room_runs_at_the_hosts_own_rate_and_sounds_the_same() {
        // A render has no hurry: at 88.2, 96 and 192 kHz the room is
        // run at the host's own rate, and falls in the time asked at
        // each pitch, as loud as at the rate it runs at when playing
        // within a decibel.
        let room = Room {
            decay: ROOMS[1].into(),
            wander: 0.0,
            ..Room::default()
        };
        let level =
            |x: &[f32], rate: f32| (band(x, rate, 1000.0).iter().sum::<f64>() * rate as f64).sqrt();
        let onset = |x: &[f32], rate: f32| {
            let all: f32 = x.iter().map(|s| s * s).sum();
            let mut so_far = 0.0;
            x.iter()
                .position(|s| {
                    so_far += s * s;
                    so_far > all * 0.05
                })
                .unwrap_or(0) as f32
                / rate
        };
        for (rate, own) in [
            (88_200.0, 44_100.0),
            (96_000.0, 48_000.0),
            (192_000.0, 48_000.0),
        ] {
            let (plain, _) = rung(own, &room, 1.6);
            let (left, right) = rung_in(Reverb::whole(rate), rate, &room, 1.6);
            for (hz, want) in DECAY_AT.iter().zip(ROOMS[1]).take(4) {
                let got = (t60(&band(&left, rate, *hz), rate)
                    + t60(&band(&right, rate, *hz), rate))
                    / 2.0;
                assert!(
                    (got / want - 1.0).abs() < 0.05,
                    "{rate}: {got} s at {hz} Hz, asked {want}"
                );
            }
            let db = 20.0 * (level(&left, rate) / level(&plain, own)).log10();
            assert!(db.abs() < 1.0, "{rate}: {db} dB from {own}");
            // As the same room halved, and that is within a millisecond
            // and a half of the room at its own rate.
            let late = onset(&left, rate) - onset(&plain, own);
            assert!(
                (0.0..0.0015).contains(&late),
                "{rate}: starts {late} s later"
            );
        }
    }

    // By how many samples `late` lies after `soon`, where the two are
    // most alike.
    fn lag(late: &[f32], soon: &[f32], most: isize) -> isize {
        let alike = |by: isize| -> f64 {
            let from = most as usize;
            (from..soon.len() - from)
                .map(|i| late[i.wrapping_add_signed(by)] as f64 * soon[i] as f64)
                .sum()
        };
        (-most..=most)
            .max_by(|a, b| alike(*a).total_cmp(&alike(*b)))
            .unwrap_or(0)
    }

    #[test]
    fn a_render_begins_where_playing_does() {
        // A part bounced and the same part played live are laid side
        // by side: the room is under both at the same moment, whether
        // it runs at the host's rate or waits for its filters. In every
        // style, and with a predelay as without.
        for rate in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 176_400.0, 192_000.0] {
            for style in Style::ALL {
                for predelay in [0.0, 20.0] {
                    let room = Room {
                        style,
                        wander: 0.0,
                        ..Room::default()
                    };
                    let heard = |mut reverb: Reverb| {
                        reverb.set_predelay(predelay);
                        rung_in(reverb, rate, &room, 0.25).0
                    };
                    let by = lag(&heard(Reverb::new(rate)), &heard(Reverb::whole(rate)), 300);
                    // A plate's steel is tuned a hair apart at each.
                    let us = by as f32 * 1e6 / rate;
                    assert!(us.abs() < 35.0, "{rate} {style:?} {predelay}: {us} us");
                }
            }
        }
    }

    #[test]
    fn a_reset_is_quick_and_what_was_in_the_room_is_gone() {
        // A reset marks the lines empty and does not clear them, so
        // it takes microseconds where clearing a large room took a
        // third of a millisecond at 96 kHz, longer than a small
        // buffer lasts. After it the room is silent, and a click
        // rings exactly as in a new room.
        for rate in [48_000.0, 96_000.0] {
            let room = Room {
                size: 2.0,
                ..Room::default()
            };
            let mut used = Reverb::new(rate);
            used.set(&room);
            let mut scatter = Scatter(7);
            for _ in 0..(rate * 3.0) as usize {
                let x = scatter.next() - 0.5;
                used.next(x, -x);
            }
            let mut took: Vec<std::time::Duration> = (0..9)
                .map(|_| {
                    let at = std::time::Instant::now();
                    used.reset();
                    at.elapsed()
                })
                .collect();
            took.sort();
            assert!(
                took[4] < std::time::Duration::from_micros(40),
                "{rate}: a reset took {:?}",
                took[4]
            );
            let mut fresh = Reverb::new(rate);
            fresh.set(&room);
            fresh.reset();
            for i in 0..(rate * 2.0) as usize {
                let x = if i == 1000 { 1.0 } else { 0.0 };
                let (a, b) = (used.next(x, x), fresh.next(x, x));
                assert!(
                    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6,
                    "{rate}: sample {i}, {a:?} against a new room's {b:?}"
                );
            }
        }
    }

    #[test]
    fn a_room_asked_for_what_it_cannot_give_is_still_a_room() {
        // The far corners: the largest and smallest rooms, the top
        // asked to fall in a twentieth of a second beside the bass in
        // a minute, and the other way about. What cannot be met is
        // met as nearly as it can be, and every line's loss, and all
        // that comes out, is a number that does not grow.
        let corners = [
            [0.23, 0.21, 0.2, 0.09, 0.04],
            [60.0, 30.0, 10.0, 0.5, 0.05],
            [0.05, 0.5, 10.0, 30.0, 60.0],
            [0.05; BANDS],
            [60.0; BANDS],
            [60.0, 0.05, 60.0, 0.05, 60.0],
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for decay in corners {
                for size in [SIZE.0, 1.0, SIZE.1] {
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        size,
                        decay: decay.into(),
                        ..Room::default()
                    });
                    for loss in reverb.losses.iter() {
                        let all = std::iter::once(loss.gain)
                            .chain(loss.filters.iter().flatten().copied());
                        assert!(
                            all.into_iter().all(f64::is_finite),
                            "{rate}, size {size}, {decay:?}: a loss that is not a number"
                        );
                    }
                    let mut scatter = Scatter(11);
                    let mut loudest = 0.0f32;
                    for _ in 0..(rate * 2.0) as usize {
                        let x = scatter.next() - 0.5;
                        let (l, r) = reverb.next(x, -x);
                        loudest = loudest.max(l.abs()).max(r.abs());
                    }
                    assert!(
                        loudest.is_finite() && loudest < 40.0,
                        "{rate}, size {size}, {decay:?}: {loudest}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_five_pitches_can_be_moved_and_every_line_still_falls_as_asked() {
        // Each row: where the five are put, and the times asked there.
        let cases: [([f32; BANDS], [f32; BANDS]); 5] = [
            (
                [40.0, 160.0, 640.0, 2500.0, 10_000.0],
                [2.4, 2.2, 2.0, 1.5, 0.8],
            ),
            (
                [100.0, 400.0, 1500.0, 5000.0, 12_000.0],
                [3.0, 2.0, 2.5, 1.2, 0.6],
            ),
            // Unevenly apart: close at the bottom, wide at the top.
            (
                [80.0, 200.0, 800.0, 3000.0, 12_000.0],
                [1.2, 1.6, 2.0, 1.4, 0.7],
            ),
            // As close as they go, an octave each.
            (
                [250.0, 500.0, 1000.0, 2000.0, 4000.0],
                [2.0, 1.8, 1.6, 1.4, 1.2],
            ),
            (
                [30.0, 300.0, 600.0, 6000.0, 12_000.0],
                [4.0, 3.0, 2.5, 1.5, 1.0],
            ),
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (at, decay) in cases {
                for size in [0.25, 1.0] {
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        decay: Decay::at(&both(at, decay)),
                        size,
                        ..Room::default()
                    });
                    let own = reverb.rate;
                    for (want, loss) in reverb.rounds().iter().zip(reverb.losses.iter()) {
                        let secs = (want / own) as f64;
                        for (hz, want) in at.iter().zip(decay) {
                            let got = -60.0 * secs / loss.db_of(turn(*hz as f64, own));
                            assert!(
                                (got / want as f64 - 1.0).abs() < 0.02,
                                "{rate}, {at:?}, size {size}: {got} s at {hz} Hz for {want}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn moved_pitches_leave_no_pitch_between_them_outside_its_neighbours() {
        // With the five moved, the time between two of them is still
        // between their two times, give or take a twentieth.
        let at: [f32; BANDS] = [80.0, 200.0, 800.0, 3000.0, 12_000.0];
        let decay: [f32; BANDS] = [1.2, 1.6, 2.0, 1.4, 0.7];
        let mut reverb = Reverb::new(RATE);
        reverb.set(&Room {
            decay: Decay::at(&both(at, decay)),
            ..Room::default()
        });
        for (want, loss) in reverb.rounds().iter().zip(reverb.losses.iter()) {
            let secs = (want / RATE) as f64;
            for k in 0..BANDS - 1 {
                let (low, high) = (decay[k].min(decay[k + 1]), decay[k].max(decay[k + 1]));
                for step in 1..8 {
                    let hz: f32 = at[k] * (at[k + 1] / at[k]).powf(step as f32 / 8.0);
                    let got = -60.0 * secs / loss.db_of(turn(hz as f64, RATE));
                    assert!(
                        got > low as f64 * 0.95 && got < high as f64 * 1.05,
                        "{got} s at {hz} Hz, between {low} and {high}"
                    );
                }
            }
        }
    }

    #[test]
    fn pitches_put_too_close_or_out_of_order_are_moved_apart() {
        for rate in [44_100.0f32, 48_000.0, 32_000.5] {
            let cases: [[f32; BANDS]; 4] = [
                [1000.0, 500.0, 250.0, 125.0, 63.0],
                [1000.0; BANDS],
                [5.0, 6.0, 40_000.0, 50_000.0, f32::NAN],
                [f32::NAN, f32::INFINITY, -3.0, 0.0, 1.0],
            ];
            for at in cases {
                let hz = placed(&Decay::at(&both(at, [2.0; BANDS])), rate);
                assert!(hz[0] >= 20.0 && hz[BANDS - 1] <= rate as f64 * 0.4 + 1e-6);
                for k in 1..BANDS {
                    assert!(
                        hz[k] >= hz[k - 1] * APART - 1e-9,
                        "{at:?} at {rate}: {hz:?}"
                    );
                }
                // And the room so set is a room: it rings and dies.
                let (l, _) = rung(
                    rate,
                    &Room {
                        decay: Decay::at(&both(at, [2.0; BANDS])),
                        ..Room::default()
                    },
                    6.0,
                );
                let n = (rate * 0.5) as usize;
                let power = |part: &[f32]| part.iter().map(|x| (x * x) as f64).sum::<f64>();
                let (first, last) = (power(&l[..n]), power(&l[l.len() - n..]));
                assert!(
                    first > 1e-6 && last < first * 1e-4,
                    "{at:?}: {first} {last}"
                );
            }
            // The five as they are by default are left where they are
            // wherever the rate can carry them.
            if rate >= 44_100.0 {
                let hz = placed(&Decay::default(), rate);
                for (got, want) in hz.iter().zip(DECAY_AT) {
                    assert_eq!(*got, want as f64);
                }
            }
        }
    }

    #[test]
    fn frozen_with_the_lines_wandering_the_room_still_loses_nothing() {
        // A line read between two samples along a drawn curve loses a
        // little of its top each time round, and a frozen room that
        // wanders fades. Read through an allpass it does not.
        let mut reverb = Reverb::new(RATE);
        let mut room = Room {
            wander: 1.0,
            ..Room::default()
        };
        reverb.set(&room);
        let mut scatter = Scatter(7);
        for _ in 0..(RATE * 0.5) as usize {
            let x = scatter.next() - 0.5;
            reverb.next(x, -x);
        }
        room.frozen = true;
        reverb.set(&room);
        let mut power = |secs: f32| {
            (0..(RATE * secs) as usize)
                .map(|_| {
                    let (l, r) = reverb.next(0.0, 0.0);
                    (l * l + r * r) as f64
                })
                .sum::<f64>()
                / (RATE * secs) as f64
        };
        let first = power(4.0);
        let _ = power(52.0);
        let last = power(4.0);
        let change = 10.0 * (last / first).log10();
        assert!(
            first > 1e-6 && change.abs() < 0.5,
            "{change} dB after a minute"
        );
    }

    #[test]
    fn ten_points_an_octave_apart_are_each_met_by_every_line() {
        // The accurate designs' graphic equaliser: ten, an octave
        // apart. Three shapes: a hall's slope, a bumpy one, and one
        // that is long in the middle.
        let shapes: [[f32; MOST]; 3] = [
            [2.6, 2.5, 2.4, 2.3, 2.2, 2.0, 1.8, 1.5, 1.1, 0.8],
            [2.0, 2.4, 1.8, 2.2, 1.7, 2.1, 1.6, 1.9, 1.4, 1.2],
            [1.0, 1.2, 1.5, 2.0, 2.6, 3.0, 2.4, 1.8, 1.2, 0.9],
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for shape in shapes {
                let points: [Point; MOST] =
                    std::array::from_fn(|k| point(31.5 * 2f32.powi(k as i32), shape[k]));
                for size in [0.25, 1.0] {
                    for at in points {
                        let (least, most) = times(rate, size, &points, at.hz);
                        let want = at.secs as f64;
                        assert!(
                            (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                            "{rate}, size {size}, {shape:?}: {least} to {most} s at {} Hz",
                            at.hz
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn any_number_of_points_from_one_to_ten_is_met() {
        for count in 1..=MOST {
            // Spread evenly, as a ratio, from 30 Hz to 15 kHz (which is
            // ten an octave apart, as close as they go), the
            // times falling from three seconds to one.
            let points: Vec<Point> = (0..count)
                .map(|k| {
                    let along = k as f32 / (count.max(2) - 1) as f32;
                    point(30.0 * 512f32.powf(along), 3.0 - 2.0 * along)
                })
                .collect();
            for at in &points {
                let (least, most) = times(RATE, 1.0, &points, at.hz);
                let want = at.secs as f64;
                assert!(
                    (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                    "{count} points: {least} to {most} s at {} Hz",
                    at.hz
                );
            }
        }
        // One point is one time at every pitch.
        for hz in [30.0, 300.0, 3000.0, 15_000.0] {
            let (least, most) = times(RATE, 1.0, &[point(1000.0, 1.7)], hz);
            assert!((least - 1.7).abs() < 0.01 && (most - 1.7).abs() < 0.01);
        }
        // None at all, or more than ten, is still a room.
        assert_eq!(Decay::of(&[]).points().len(), 1);
        assert_eq!(Decay::of(&[point(100.0, 1.0); 14]).points().len(), MOST);
    }

    #[test]
    fn many_filters_read_together_say_what_each_says_alone() {
        let mut scatter = Scatter(5);
        let filters: [[f64; 5]; FILTERS] = std::array::from_fn(|k| {
            let turn = 0.003 * 2f64.powi(k as i32);
            let db = 40.0 * scatter.next() as f64 - 20.0;
            match k {
                0 => Filter::Low { turn },
                1 => Filter::High { turn },
                _ => Filter::Bell { turn, sharp: 0.8 },
            }
            .made(db)
        });
        let all = Given::by(&filters);
        for step in 0..50 {
            let phi = (0.0005 * 1.17f64.powi(step)).sin().powi(2);
            let each = filters.map(|filter| filter_db(&filter, phi).to_bits());
            assert_eq!(all.at(phi, FILTERS).map(f64::to_bits), each, "at {phi}");
        }
    }

    #[test]
    fn a_few_points_far_apart_in_time_are_met_too() {
        // Eight or ten to one between neighbours, which a line of shelves
        // that climb on past its ends could only meet by losing nothing
        // there.
        for points in [
            [(1000.0, 5.0), (8000.0, 0.5)].as_slice(),
            &[(1000.0, 0.5), (8000.0, 5.0)],
            &[(100.0, 8.0), (300.0, 1.0)],
            &[(3000.0, 1.0), (9000.0, 8.0)],
            &[(200.0, 5.0), (1500.0, 0.5), (6000.0, 0.6)],
        ] {
            let points: Vec<Point> = points.iter().map(|(hz, secs)| point(*hz, *secs)).collect();
            for at in &points {
                let (least, most) = times(RATE, 1.0, &points, at.hz);
                let want = at.secs as f64;
                assert!(
                    (least / want - 1.0).abs() < 0.03 && (most / want - 1.0).abs() < 0.03,
                    "{points:?}: {least} to {most} s at {} Hz",
                    at.hz
                );
            }
        }
    }

    #[test]
    fn a_point_with_a_width_of_its_own_reaches_as_far_as_it_is_wide() {
        // Two seconds at every point but 250 Hz, which is one. Narrow,
        // the dip is over half an octave away; wide, it is not.
        let with = |wide: f32| -> [Point; BANDS] {
            std::array::from_fn(|k| Point {
                hz: DECAY_AT[k],
                secs: if k == 1 { 1.0 } else { 2.0 },
                wide: if k == 1 { wide } else { 0.0 },
                stands: Stands::Bell,
            })
        };
        let beside = 250.0 * 2f32.powf(0.5);
        let mut last = 0.0;
        for wide in [4.0, 2.0, 1.0, 0.5] {
            let points = with(wide);
            // Whatever the width, the five are met.
            for at in points {
                let (least, most) = times(RATE, 1.0, &points, at.hz);
                let want = at.secs as f64;
                assert!(
                    (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                    "{wide} octaves wide: {least} to {most} s at {} Hz",
                    at.hz
                );
            }
            // The narrower, the nearer two seconds half an octave off.
            let (least, _) = times(RATE, 1.0, &points, beside);
            assert!(
                least > last + 0.05,
                "{wide} octaves: {least} s after {last}"
            );
            last = least;
        }
        // Half an octave wide is a quarter either side to half its
        // depth, so half an octave off about a fifth of it is left.
        assert!(
            last > 1.6,
            "half an octave wide, half an octave off: {last} s"
        );
        // No width given is the width its neighbours set: 63 Hz to
        // 1 kHz is a hair under four octaves, half of that is two,
        // and a quarter over that is what the bell is given.
        // Given that width outright the line is no longer held to a
        // straight one beside the point, which here is a hundredth.
        let (follows, _) = times(RATE, 1.0, &with(0.0), beside);
        let set = (1000f32 / 63.0).log2() * 0.5 * REACH as f32;
        let (same, _) = times(RATE, 1.0, &with(set), beside);
        assert!((follows / same - 1.0).abs() < 0.02, "{follows} and {same}");
    }

    const SHAPES: [[f32; MOST]; 3] = [
        [2.6, 2.5, 2.4, 2.3, 2.2, 2.0, 1.8, 1.5, 1.1, 0.8],
        [2.0, 2.4, 1.8, 2.2, 1.7, 2.1, 1.6, 1.9, 1.4, 1.2],
        [1.0, 1.2, 1.5, 2.0, 2.6, 3.0, 2.4, 1.8, 1.2, 0.9],
    ];

    #[test]
    fn points_half_an_octave_apart_are_each_met_by_every_line() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for shape in SHAPES {
                let points: [Point; MOST] =
                    std::array::from_fn(|k| point(200.0 * 2f32.powf(k as f32 / 2.0), shape[k]));
                for size in [0.25, 1.0, 2.0] {
                    for at in points {
                        let (least, most) = times(rate, size, &points, at.hz);
                        let want = at.secs as f64;
                        assert!(
                            (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                            "{rate}, size {size}, {shape:?}: {least} to {most} s at {} Hz",
                            at.hz
                        );
                    }
                }
            }
        }
    }

    // The rate of fall (one over the time) between two points,
    // against a straight line over pitch from one to the other:
    // the furthest any line strays, as a share. The closer the
    // points are drawn, the nearer the line is kept.
    fn strays(points: &[Point]) -> f64 {
        let mut worst = 0.0f64;
        for pair in points.windows(2) {
            for step in 1..16 {
                let along = step as f64 / 16.0;
                let hz = pair[0].hz as f64 * (pair[1].hz as f64 / pair[0].hz as f64).powf(along);
                let want =
                    1.0 / ((1.0 - along) / pair[0].secs as f64 + along / pair[1].secs as f64);
                let (least, most) = times(RATE, 1.0, points, hz as f32);
                worst = worst
                    .max((least / want - 1.0).abs())
                    .max((most / want - 1.0).abs());
            }
        }
        worst
    }

    #[test]
    fn between_two_points_the_fall_keeps_near_a_straight_line() {
        for shape in SHAPES {
            let octaves: [Point; MOST] =
                std::array::from_fn(|k| point(31.5 * 2f32.powi(k as i32), shape[k]));
            let halves: [Point; MOST] =
                std::array::from_fn(|k| point(200.0 * 2f32.powf(k as f32 / 2.0), shape[k]));
            let (wide, close) = (strays(&octaves), strays(&halves));
            // Five in a hundred is what an ear can tell.
            assert!(wide < 0.05, "{shape:?}, an octave apart: {wide}");
            assert!(close < 0.03, "{shape:?}, half an octave apart: {close}");
        }
        let hall: [Point; BANDS] =
            std::array::from_fn(|k| point(DECAY_AT[k], [2.4, 2.2, 2.0, 1.5, 0.8][k]));
        let five = strays(&hall);
        assert!(five < 0.05, "the hall at five points: {five}");
        // Two to one and back within four octaves, five times over.
        let up_and_down: [Point; BANDS] =
            std::array::from_fn(|k| point(DECAY_AT[k], [1.0, 2.0, 3.0, 2.0, 1.0][k]));
        let hard = strays(&up_and_down);
        assert!(hard < 0.05, "up and down at five points: {hard}");
    }

    // A room of two seconds, but for one point at 500 Hz.
    fn but_for(secs: f32, wide: f32, stands: Stands) -> [Point; 4] {
        let point = Point {
            hz: 500.0,
            secs,
            wide,
            stands,
        };
        let two = |hz| Point::at(hz, 2.0);
        [two(63.0), point, two(4000.0), two(16_000.0)]
    }

    #[test]
    fn a_notch_keeps_to_its_width_however_deep_it_goes() {
        for size in [0.5, 1.0] {
            for wide in [0.25, 0.5, 1.0] {
                for secs in [1.0, 0.5, 0.2] {
                    let at = |octaves: f32, stands| {
                        let points = but_for(secs, wide, stands);
                        times(RATE, size, &points, 500.0 * 2f32.powf(octaves))
                    };
                    let name = format!("size {size}, {wide} octaves, {secs} s");
                    let (least, most) = at(0.0, Stands::Notch);
                    let want = secs as f64;
                    assert!(least > 0.97 * want && most < 1.03 * want, "{name}: {least}");
                    for side in [-1.0, 1.0] {
                        // At its edge three quarters of the room is there, and
                        // as far again out all but a twentieth.
                        let (edge, _) = at(side * 0.5 * wide, Stands::Notch);
                        assert!(edge > 1.4, "{name}: {edge} s at its edge");
                        let (out, most) = at(side * 1.5 * wide, Stands::Notch);
                        assert!(out > 1.85 && most < 2.05, "{name}: {out} s outside");
                    }
                }
            }
            // Where a bell as narrow and as deep takes most of it.
            let (bell, _) = times(RATE, size, &but_for(0.2, 0.25, Stands::Bell), 595.0);
            let (notch, _) = times(RATE, size, &but_for(0.2, 0.25, Stands::Notch), 595.0);
            assert!(notch > 1.7 && bell < 1.0, "size {size}: {notch} and {bell}");
        }
    }

    #[test]
    fn a_notch_can_be_a_pitch_that_rings_on() {
        let at = |octaves: f32| {
            let points = but_for(8.0, 0.5, Stands::Notch);
            times(RATE, 1.0, &points, 500.0 * 2f32.powf(octaves))
        };
        let (least, most) = at(0.0);
        assert!(least > 7.7 && most < 8.3, "{least} to {most} s");
        for side in [-1.0, 1.0] {
            let ((_, edge), (_, out)) = (at(side * 0.25), at(side * 0.75));
            assert!(
                edge < 2.8 && out < 2.2,
                "{edge} s at its edge, {out} outside"
            );
        }
    }

    #[test]
    fn a_shelf_in_the_middle_is_level_with_a_step_at_each_side() {
        for size in [0.5, 1.0] {
            for (wide, secs) in [(1.5, 1.0), (2.0, 1.0), (3.0, 1.0), (2.0, 3.0), (3.0, 4.0)] {
                let points = but_for(secs, wide, Stands::Shelf);
                let at = |octaves: f32| times(RATE, size, &points, 500.0 * 2f32.powf(octaves));
                let name = format!("size {size}, {wide} octaves, {secs} s");
                let want = secs as f64;
                for within in [-0.25, -0.12, 0.0, 0.12, 0.25] {
                    let (least, most) = at(within * wide);
                    assert!(
                        least > 0.88 * want && most < 1.12 * want,
                        "{name}: {least} to {most} s at {within} of it"
                    );
                }
                for side in [-1.0, 1.0] {
                    // Half way at its edge, by how fast it falls.
                    let half = 2.0 / (1.0 / want + 0.5);
                    let (edge, _) = at(side * 0.5 * wide);
                    assert!(
                        (edge / half - 1.0).abs() < 0.12,
                        "{name}: {edge} for {half}"
                    );
                    let (least, most) = at(side * (0.5 * wide + 0.8));
                    assert!(
                        least > 1.8 && most < 2.2,
                        "{name}: {least} to {most} outside"
                    );
                }
            }
        }
    }

    #[test]
    fn a_ringing_pitch_is_heard_to_go_and_the_ones_beside_it_to_stay() {
        // By the sound itself and not the filters. A band of this test's is
        // an octave wide.
        let took = |wide, stands, at: [f32; 3]| {
            let room = Room {
                decay: Decay::of(&but_for(0.5, wide, stands)),
                wander: 0.0,
                ..Room::default()
            };
            let (left, _) = rung(RATE, &room, 3.0);
            at.map(|hz| t60(&band(&left, RATE, hz), RATE))
        };
        let notch = took(0.5, Stands::Notch, [500.0, 250.0, 1000.0]);
        let shelf = took(3.0, Stands::Shelf, [500.0, 88.0, 2800.0]);
        println!("{notch:.2?} {shelf:.2?}");
        assert!(notch[1] > 1.75 && notch[2] > 1.75, "{notch:?}");
        assert!((0.45..0.65).contains(&shelf[0]), "{shelf:?}");
        assert!(shelf[1] > 1.7 && shelf[2] > 1.7, "{shelf:?}");
    }

    #[test]
    fn a_point_pulled_right_down_leaves_the_rest_of_the_room_as_it_was() {
        // One pitch asked to fall sooner than the filters can have it
        // beside long ones. It falls as soon as it can, and no line is
        // turned down at every pitch for it: an ordinary room of six
        // seconds with its middle at a quarter of one rang for four.
        for size in [0.25, 0.5, 1.0, 2.0] {
            for long in [1.0f32, 2.5, 6.0, 20.0] {
                for (which, low) in [("top", 4), ("middle", 2), ("bottom", 0)] {
                    let mut before = f64::MAX;
                    for step in 0..24 {
                        let short = long * 0.1f32.powf(step as f32 / 11.0);
                        if short < 0.1 {
                            break;
                        }
                        let mut secs = [long; BANDS];
                        secs[low] = short;
                        let points: Vec<Point> = (DECAY_AT.iter().zip(secs))
                            .map(|(hz, secs)| Point::at(*hz, secs))
                            .collect();
                        let name = format!("{which} at {short:.2} of {long}, size {size}");
                        for (k, point) in points.iter().enumerate() {
                            let (least, most) = times(RATE, size, &points, point.hz);
                            if k != low {
                                let want = long as f64;
                                let near = least > 0.8 * want && most < 1.15 * want;
                                assert!(near, "{name}: {least:.2} to {most:.2} at {}", point.hz);
                                continue;
                            }
                            assert!(least > 0.85 * short as f64, "{name}: {least}");
                            // Dragged down it goes down, or stays.
                            assert!(most < 1.2 * before, "{name}: {before:.3} to {most:.3}");
                            before = most.min(before);
                        }
                    }
                }
            }
        }
    }

    // Rooms of two to ten points drawn by chance, half of the ways between
    // them under a third of an octave, and one point in two or none of them
    // of a kind of its own. How far out each is at its worst point, in order.
    fn crowded(own: f32, stands: Stands) -> Vec<f64> {
        let mut scatter = Scatter(91);
        let mut off: Vec<f64> = (0..600)
            .filter_map(|n| {
                let mut hz = 60.0 + 200.0 * scatter.next();
                let points: Vec<Point> = (0..2 + n % 9)
                    .map(|_| {
                        let is_own = scatter.next() < own;
                        let at = Point {
                            hz,
                            secs: 0.8 * 3f32.powf(scatter.next()),
                            wide: match is_own {
                                true => 0.25 * 8f32.powf(scatter.next()),
                                false => 0.0,
                            },
                            stands: if is_own { stands } else { Stands::Bell },
                        };
                        hz *= 2f32.powf(match scatter.next() < 0.5 {
                            true => 0.042 + 0.29 * scatter.next(),
                            false => 0.4 + 1.1 * scatter.next(),
                        });
                        at
                    })
                    .collect();
                let fits = points.iter().all(|point| point.hz < 18_000.0);
                fits.then(|| met_near(RATE, &points, NEAREST).0)
            })
            .collect();
        off.sort_by(f64::total_cmp);
        off
    }

    #[test]
    fn a_crowd_of_points_is_met_though_some_stand_out_of_both_their_neighbours() {
        // One in thirty-seven of these had a point more than 15% out, by up
        // to twice what it was asked to ring for, and more with shelves.
        for (own, stands, out, most) in [
            (0.0, Stands::Bell, 0.02, 0.025),
            (0.5, Stands::Bell, 0.05, 0.05),
            (0.5, Stands::Notch, 0.05, 0.05),
            (0.5, Stands::Shelf, 0.05, 0.11),
        ] {
            let off = crowded(own, stands);
            let missed = off.iter().filter(|off| **off > 0.15).count() as f64 / off.len() as f64;
            let nineteen = off[off.len() * 19 / 20];
            println!("{own} {stands:?}: {missed:.3} missed, {nineteen:.3} in nineteen of twenty");
            assert!(
                missed < out && nineteen < most,
                "{own} {stands:?}: {missed}, {nineteen}"
            );
        }
    }

    #[test]
    fn nothing_that_is_heard_rings_for_more_than_twice_the_longest_asked() {
        // From the lowest pitch there is to hear to the highest a tail is
        // heard at, the points themselves and far past them both ways.
        let mut scatter = Scatter(77);
        let mut all: Vec<f64> = (0..400)
            .map(|n| {
                let mut hz = 40.0 + 60.0 * scatter.next();
                let points: Vec<Point> = (0..3 + n % 8)
                    .map_while(|_| {
                        let at = point(hz, 0.15 * 4f32.powf(scatter.next()));
                        hz *= 2f32.powf(0.4 + 1.4 * scatter.next());
                        (at.hz < 17_000.0).then_some(at)
                    })
                    .collect();
                let longest = points.iter().fold(0.0, |a: f32, p| a.max(p.secs)) as f64;
                let size = [0.25, 0.5, 1.0, 2.0][n % 4];
                let mut reverb = Reverb::new(RATE);
                reverb.set(&Room {
                    size,
                    decay: Decay::of(&points),
                    ..Room::default()
                });
                let at = |q: usize| 20.0 * 800f32.powf(q as f32 / 99.0);
                let most = (0..100).fold(0.0, |a: f32, q| a.max(reverb.time_at(at(q))));
                let over = most as f64 / longest;
                assert!(over < 2.1, "{over} times as long, size {size}: {points:?}");
                over
            })
            .collect();
        all.sort_by(f64::total_cmp);
        println!(
            "{:.2}, {:.2} in 19 of 20, {:.2}",
            all[200], all[380], all[399]
        );
        assert!(all[380] < 1.4, "{}", all[380]);
    }

    #[test]
    fn a_shelf_too_deep_for_its_width_is_rounded_and_still_met() {
        // A step falls 12 dB an octave at the most, and asked for more the
        // filters leapt about from one setting to the next.
        for wide in [0.25, 0.5, 1.0, 2.0] {
            for secs in [0.4, 0.7, 6.0] {
                let mut before = None;
                for step in 0..8 {
                    let mut points = but_for(secs, wide, Stands::Shelf);
                    points[1].hz *= 2f32.powf(step as f32 * 0.01);
                    let (least, most) = times(RATE, 1.0, &points, points[1].hz);
                    let name = format!("{wide} octaves, {secs} s, step {step}");
                    let want = secs as f64;
                    assert!(least > 0.95 * want && most < 1.05 * want, "{name}: {least}");
                    let now: Vec<f64> = (0..40)
                        .map(|q| times(RATE, 1.0, &points, 40.0 * 2f32.powf(q as f32 * 0.2)).0)
                        .collect();
                    for (was, now) in before.iter().flatten().zip(&now) {
                        let leap: f64 = now / was;
                        assert!((0.8..1.25).contains(&leap), "{name}: {was} to {now}");
                    }
                    before = Some(now);
                }
            }
        }
    }

    // Numbers from nought to one, the same ones every time.
    fn by_chance(seed: u32) -> impl FnMut() -> f32 {
        let mut at = 0x2545_F491u32.wrapping_mul(2 * seed + 1);
        move || {
            at ^= at << 13;
            at ^= at >> 17;
            at ^= at << 5;
            at as f32 / u32::MAX as f32
        }
    }

    #[test]
    fn points_that_come_and_go_and_leap_while_it_rings_do_not_bang() {
        // Inside a line one filter may cut what the next lifts by as much,
        // and the least slip between them as they moved was lifted too: a
        // room at a third of full scale came out at up to eleven.
        let all = [Stands::Bell, Stands::Notch, Stands::Shelf];
        for (stands, octaves) in all.iter().flat_map(|s| [(*s, 1.0), (*s, NEAREST)]) {
            for seed in 0..12 {
                let mut next = by_chance(seed);
                let mut points: [(Point, bool); MOST] = std::array::from_fn(|k| {
                    let hz = 40.0 * 2f32.powf(k as f32 * 0.9);
                    (Point::at(hz, 1.5 + next()), true)
                });
                let mut reverb = Reverb::new(RATE);
                let mut loudest = 0.0f32;
                for turn in 0..1500 {
                    if turn % 7 == 0 {
                        let (point, used) = &mut points[turn / 7 % MOST];
                        *used = !*used;
                        point.hz = 20.0 * 1000f32.powf(next());
                        if turn / 7 % 2 == 1 {
                            (point.wide, point.stands) = (0.25, stands);
                        }
                    }
                    let mut used: Vec<Point> = points.iter().filter(|p| p.1).map(|p| p.0).collect();
                    used.sort_by(|a, b| a.hz.total_cmp(&b.hz));
                    reverb.set(&Room {
                        decay: Decay::of(&used).as_near_as(octaves),
                        ..Room::default()
                    });
                    for _ in 0..64 {
                        let x = 0.3 * (next() - 0.5);
                        let (l, r) = reverb.next(x, x);
                        loudest = loudest.max(l.abs()).max(r.abs());
                    }
                }
                // With nothing moved it comes to between 0.31 and 0.46.
                assert!(loudest < 0.6, "{stands:?}, {octaves}, {seed}: {loudest}");
            }
        }
    }

    #[test]
    fn a_dragged_point_does_not_crackle() {
        // With nothing near it, and up to a quarter tone under another.
        let all = [Stands::Bell, Stands::Notch, Stands::Shelf];
        for (stands, octaves) in all.iter().flat_map(|s| [(*s, 1.0), (*s, NEAREST)]) {
            for (secs, most) in [(0.2, -32.0), (0.7, -45.0), (6.0, -60.0)] {
                let mut reverb = Reverb::new(RATE);
                let mut high = [crate::Svf::new(RATE); 4];
                high.iter_mut().for_each(|f| f.set(6000.0, 0.7));
                let (mut crackle, mut loudest) = (0.0f32, 0.0f32);
                for block in 0..1500 {
                    // Two octaves in a second and a third.
                    let along = (block as f32 - 500.0).max(0.0) / 1000.0;
                    let point = Point {
                        hz: 200.0 * 4f32.powf(along),
                        secs,
                        wide: 0.25,
                        stands,
                    };
                    let next = Point {
                        hz: 824.0,
                        secs: 1.0,
                        ..point
                    };
                    let decay = [Point::at(63.0, 2.0), point, next, Point::at(4000.0, 2.0)];
                    let there = match octaves == NEAREST {
                        true => &decay[..],
                        false => &[decay[0], decay[1], decay[3]],
                    };
                    reverb.set(&Room {
                        decay: Decay::of(there).as_near_as(octaves),
                        wander: 0.0,
                        ..Room::default()
                    });
                    for i in 0..64 {
                        let turn = (block * 64 + i) as f32 * 260.0 / RATE;
                        let x = 0.3 * (turn.fract() * std::f32::consts::TAU).sin();
                        let (left, _) = reverb.next(x, x);
                        let over = high.iter_mut().fold(left, |x, f| f.next(x).high);
                        if block > 480 {
                            crackle = crackle.max(over.abs());
                            loudest = loudest.max(left.abs());
                        }
                    }
                }
                let under = 20.0 * (crackle / loudest).log10();
                println!("{stands:?}, {octaves}, to {secs} s: {under:.1} dB");
                assert!(
                    under < most,
                    "{stands:?}, {octaves}, to {secs} s: {under} dB"
                );
            }
        }
    }

    #[test]
    fn notches_and_shelves_drawn_by_chance_are_each_met() {
        let mut scatter = Scatter(77);
        let (mut off, mut rooms, mut missed) = (Vec::new(), 0, 0);
        for n in 0..200 {
            let count = 5 + n % 6;
            let points: Vec<Point> = (0..count)
                .map(|k| {
                    let stands = match (scatter.next() * 6.0) as usize {
                        0 => Stands::Notch,
                        1 => Stands::Shelf,
                        _ => Stands::Bell,
                    };
                    let part = (k as f32 + 0.6 * scatter.next()) / count as f32;
                    Point {
                        hz: 40.0 * 2f32.powf(8.5 * part),
                        secs: 1.0 * 3f32.powf(scatter.next()),
                        wide: 0.0,
                        stands,
                    }
                })
                .collect();
            if points.iter().all(|p| p.stands == Stands::Bell) {
                continue;
            }
            rooms += 1;
            let mut worst = 0.0f64;
            for point in &points {
                let (least, most) = times(RATE, 0.7, &points, point.hz);
                let want = point.secs as f64;
                let far = (most / want - 1.0).abs().max((least / want - 1.0).abs());
                worst = worst.max(far);
                off.push(far);
            }
            // Nine or ten that leap from each to the next leave nothing to
            // hold the line's ends with, whatever shape they are.
            assert!(worst < 0.1 || count > 8, "{worst} off: {points:?}");
            missed += (worst > 0.1) as usize;
        }
        off.sort_by(f64::total_cmp);
        let most = off[off.len() * 19 / 20];
        println!("{rooms} rooms: {most:.3} for nineteen in twenty, {missed} missed");
        assert!(
            rooms > 150 && most < 0.03 && missed < 6,
            "{most} and {missed}"
        );
    }

    #[test]
    fn whatever_the_points_are_no_line_ever_gains() {
        // Two to ten points a third of an octave to an octave and a third
        // apart, most with a width and a shape of their own, looked at far
        // closer than the fit looks. A line that gains at any pitch rings
        // up there without end.
        for stands in [Stands::Bell, Stands::Notch, Stands::Shelf] {
            for size in [0.25, 0.6, 1.0, 2.0] {
                let mut scatter = Scatter(5);
                for n in 0..400 {
                    let mut hz = 40.0 + 300.0 * scatter.next();
                    let points: Vec<Point> = (0..2 + n % 9)
                        .map(|_| {
                            let is_own = scatter.next() < 0.6;
                            let at = Point {
                                hz,
                                secs: 0.5 * 6f32.powf(scatter.next()),
                                wide: match is_own {
                                    true => 0.25 * 8f32.powf(scatter.next()),
                                    false => 0.0,
                                },
                                stands: if is_own { stands } else { Stands::Bell },
                            };
                            hz *= 2f32.powf(0.34 + scatter.next());
                            at
                        })
                        .collect();
                    let mut reverb = Reverb::new(RATE);
                    reverb.set(&Room {
                        size,
                        decay: Decay::of(&points),
                        ..Room::default()
                    });
                    let longest = points.iter().fold(0.0, |a: f32, p| a.max(p.secs)) as f64;
                    for (round, loss) in reverb.rounds().iter().zip(reverb.losses.iter()) {
                        for step in 0..600 {
                            let hz = 15.0 * 1500f64.powf(step as f64 / 600.0);
                            let lost = -loss.db_of(turn(hz, RATE));
                            // And the line alone, with what it is given
                            // back, still gives less than it is given.
                            let back = 20.0 * (loss.lifted / loss.gain).log10();
                            assert!(lost > back, "{back} dB back of {lost} at {hz:.1} Hz");
                            // What a pitch that rang ten times as long as
                            // the longest asked would lose.
                            let least = 6.0 * (round / RATE) as f64 / longest;
                            assert!(
                                lost > least,
                                "{lost} dB at {hz} Hz, size {size}: {points:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_short_shelf_between_two_longer_points_dies_away() {
        // Released so on 28 December: it fell for a second, and then rang
        // up past full scale and on.
        let shelf = Point {
            hz: 405.0,
            secs: 0.53,
            wide: 0.62,
            stands: Stands::Shelf,
        };
        let points = [Point::at(301.0, 2.2), shelf, Point::at(558.0, 0.64)];
        let room = Room {
            size: 0.25,
            decay: Decay::of(&points),
            ..Room::default()
        };
        let (left, _) = rung(RATE, &room, 8.0);
        let loudest = |from: f32, to: f32| {
            let part = &left[(from * RATE) as usize..(to * RATE) as usize];
            part.iter().fold(0.0f32, |a, x| a.max(x.abs()))
        };
        let (first, last) = (loudest(0.0, 0.5), loudest(7.0, 8.0));
        assert!(
            last < first * 1e-3,
            "{first} at first, {last} after seven seconds"
        );
    }

    #[test]
    fn narrow_points_drawn_by_chance_are_each_met() {
        // Points as near as they go or octaves apart, half of them with
        // a width of their own, of any size.
        let mut scatter = Scatter(31);
        let mut worst: Vec<f64> = Vec::new();
        for _ in 0..200 {
            let mut hz = 30.0 + 70.0 * scatter.next();
            let points: [Point; BANDS] = std::array::from_fn(|_| {
                let at = Point {
                    hz,
                    secs: 1.0 + 2.0 * scatter.next(),
                    wide: match scatter.next() < 0.5 {
                        true => 0.25 * 16f32.powf(scatter.next()),
                        false => 0.0,
                    },
                    stands: Stands::Bell,
                };
                hz *= 2f32.powf(0.5 + 1.3 * scatter.next());
                at
            });
            worst.push(points.iter().fold(0.0, |worst, at| {
                let (least, most) = times(RATE, 1.0, &points, at.hz);
                let want = at.secs as f64;
                worst.max(1.0 - least / want).max(most / want - 1.0)
            }));
        }
        worst.sort_by(f64::total_cmp);
        println!(
            "half {:.3}, 95 in 100 {:.3}, all {:.3?}",
            worst[100],
            worst[189],
            &worst[190..]
        );
        // Three rooms in two hundred miss a point by more than a
        // twentieth, and none by a tenth.
        assert!(worst[100] < 0.01 && worst[189] < 0.02 && worst[196] < 0.05);
        assert!(worst[199] < 0.1);
    }

    #[test]
    fn however_unevenly_points_stand_the_fall_between_keeps_near_the_line() {
        // A hundred rooms drawn by chance: five points, each from two
        // fifths of an octave to nearly three over the one before, its
        // time up to twice or half as long. Half of them stray under a
        // twentieth at the worst, nine in ten under a twelfth, and
        // none by much over a tenth.
        let mut scatter = Scatter(77);
        let mut worst: Vec<f64> = Vec::new();
        while worst.len() < 100 {
            let (mut hz, mut secs) = (30.0 + 70.0 * scatter.next(), 1.0 + 3.0 * scatter.next());
            let points: [Point; BANDS] = std::array::from_fn(|_| {
                let at = point(hz, secs);
                hz *= 2f32.powf(0.4 + 2.4 * scatter.next());
                secs = (secs * 2f32.powf(2.0 * scatter.next() - 1.0)).clamp(0.4, 6.0);
                at
            });
            if points[BANDS - 1].hz < 16_000.0 {
                worst.push(strays(&points));
            }
        }
        worst.sort_by(f64::total_cmp);
        println!(
            "half {}, nine in ten {}, all {}",
            worst[50], worst[90], worst[99]
        );
        assert!(worst[50] < 0.05 && worst[90] < 0.085 && worst[99] < 0.12);
    }

    #[test]
    fn points_a_third_of_an_octave_apart_are_each_met_by_every_line() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for shape in SHAPES {
                let points: [Point; MOST] =
                    std::array::from_fn(|k| point(300.0 * 2f32.powf(k as f32 / 3.0), shape[k]));
                for size in [0.25, 1.0, 2.0] {
                    for at in points {
                        let (least, most) = times(rate, size, &points, at.hz);
                        let want = at.secs as f64;
                        assert!(
                            (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                            "{rate}, size {size}, {shape:?}: {least} to {most} s at {} Hz",
                            at.hz
                        );
                    }
                }
            }
        }
    }

    // The furthest any line is from the time asked at any of the points,
    // which are let as near as `octaves`, and the least it loses over
    // the whole of what is heard, in dB.
    fn met_near(rate: f32, points: &[Point], octaves: f32) -> (f64, f64) {
        let mut reverb = Reverb::new(rate);
        reverb.set(&Room {
            decay: Decay::of(points).as_near_as(octaves),
            ..Room::default()
        });
        let own = reverb.rate;
        let (mut worst, mut least) = (0.0f64, f64::MAX);
        for (want, loss) in reverb.rounds().iter().zip(reverb.losses.iter()) {
            for at in points {
                let got = -60.0 * (want / own) as f64 / loss.db_of(turn(at.hz as f64, own));
                worst = worst.max((got / at.secs as f64 - 1.0).abs());
            }
            for step in 0..400 {
                let hz = 20.0 * 1000f64.powf(step as f64 / 400.0);
                least = least.min(-loss.db_of(turn(hz, own)));
            }
        }
        (worst, least)
    }

    #[test]
    fn two_points_let_near_are_each_met_a_quarter_tone_apart() {
        // What each is, how unlike what is round it, how far apart in
        // octaves, and how near the times asked are met.
        let cases = [
            (0.25, Stands::Bell, 4.0, 1.0 / 24.0, 0.01),
            (0.25, Stands::Notch, 4.0, 1.0 / 24.0, 0.01),
            (0.0, Stands::Bell, 1.25, 1.0 / 24.0, 0.05),
            (0.0, Stands::Bell, 1.5, 1.0 / 24.0, 0.08),
            (0.0, Stands::Bell, 2.0, 1.0 / 24.0, 0.02),
            (0.0, Stands::Bell, 2.0, 1.0 / 6.0, 0.03),
            (0.0, Stands::Bell, 4.0, 1.0 / 24.0, 0.12),
        ];
        for (wide, stands, times, octaves, most) in cases {
            for (rate, hz) in [(44_100.0, 100.0), (48_000.0, 440.0), (96_000.0, 3000.0)] {
                // Both of them the short one, or the second alone.
                for first in [2.0, 2.0 / times] {
                    let of = |k: i32, secs: f32| Point {
                        hz: hz * 2f32.powf(k as f32 * octaves),
                        secs,
                        wide,
                        stands,
                    };
                    let points = [
                        point(63.0, 2.0),
                        of(0, first),
                        of(1, 2.0 / times),
                        point(16_000.0, 1.5),
                    ];
                    // A hair under, for what a pitch is rounded to.
                    let (off, least) = met_near(rate, &points, octaves * 0.999);
                    assert!(off < most && least > 0.0, "{points:?}: {off}, {least} dB");
                }
            }
        }
    }

    #[test]
    fn points_let_near_and_drawn_by_chance_are_met_and_never_gain() {
        // Two to ten points, half of the ways between them under a third
        // of an octave and down to a quarter tone. Nineteen in twenty are
        // met; a rare one asks for a line steeper than any filter is, and
        // rings short of what was asked. A shelf is as near as that only
        // where it has room for its steps: one in twenty of these is a
        // quarter out a third of an octave from the next already.
        for (own, stands, most) in [
            (0.0, Stands::Bell, 0.03),
            (0.5, Stands::Bell, 0.1),
            (0.5, Stands::Notch, 0.1),
            (0.5, Stands::Shelf, 0.35),
            (1.0, Stands::Bell, 0.05),
        ] {
            let mut scatter = Scatter(91);
            let mut off: Vec<f64> = Vec::new();
            for n in 0..200 {
                let mut hz = 60.0 + 200.0 * scatter.next();
                let points: Vec<Point> = (0..2 + n % 9)
                    .map(|_| {
                        let is_own = scatter.next() < own;
                        let at = Point {
                            hz,
                            secs: 0.8 * 3f32.powf(scatter.next()),
                            wide: match is_own {
                                true => 0.25 * 4f32.powf(scatter.next()),
                                false => 0.0,
                            },
                            stands: if is_own { stands } else { Stands::Bell },
                        };
                        hz *= 2f32.powf(match scatter.next() < 0.5 {
                            true => 0.042 + 0.29 * scatter.next(),
                            false => 0.4 + 1.1 * scatter.next(),
                        });
                        at
                    })
                    .collect();
                if points.iter().any(|point| point.hz > 18_000.0) {
                    continue;
                }
                let (worst, least) = met_near(RATE, &points, NEAREST);
                assert!(least > 0.0, "gains {least} dB: {points:?}");
                off.push(worst);
            }
            off.sort_by(f64::total_cmp);
            let at = |share: usize| off[(off.len() - 1) * share / 100];
            println!(
                "{own} {stands:?}: {:.4} {:.4} {:.4} {:.4}",
                at(50),
                at(90),
                at(95),
                at(100)
            );
            assert!(
                at(50) < 0.015 && at(95) < most,
                "{own} {stands:?}: {}",
                at(95)
            );
        }
    }

    #[test]
    fn points_stop_a_third_of_an_octave_apart_unless_they_are_let_nearer() {
        let two = Decay::at(&[(1000.0, 2.0), (1010.0, 1.0)]);
        // How near they are let, and how far apart they come to stand.
        let cases = [
            (None, 1.0 / 3.0),
            (Some(1.0), 1.0 / 3.0),
            (Some(0.1), 0.1),
            (Some(0.0), NEAREST),
            (Some(f32::NAN), NEAREST),
        ];
        for (octaves, want) in cases {
            let decay = octaves.map_or(two, |octaves| two.as_near_as(octaves));
            let hz = placed(&decay, RATE);
            let got = (hz[1] / hz[0]).log2();
            assert!((got - want as f64).abs() < 1e-6, "{octaves:?}: {got}");
        }
        let near = placed(
            &Decay::at(&[(1000.0, 2.0), (1100.0, 1.0)]).as_near_as(0.0),
            RATE,
        );
        assert_eq!(near[..2], [1000.0, 1100.0]);
    }

    #[test]
    fn any_point_can_be_narrow_the_middle_and_the_ends_too() {
        // Two seconds at every pitch but one point, which is one and
        // half an octave wide: an octave either side of it the room
        // is two seconds again, whichever point it is.
        for narrow in 0..BANDS {
            let points: [Point; BANDS] = std::array::from_fn(|k| Point {
                hz: [100.0, 300.0, 1000.0, 3000.0, 9000.0][k],
                secs: if k == narrow { 1.0 } else { 2.0 },
                wide: if k == narrow { 0.5 } else { 0.0 },
                stands: Stands::Bell,
            });
            let hz = points[narrow].hz;
            for (at, want, near) in [(hz, 1.0, 0.02), (hz * 0.5, 2.0, 0.1), (hz * 2.0, 2.0, 0.1)] {
                let (least, most) = times(RATE, 1.0, &points, at);
                assert!(
                    (least / want - 1.0).abs() < near && (most / want - 1.0).abs() < near,
                    "point {narrow} narrow: {least} to {most} s at {at} Hz, not {want}"
                );
            }
        }
    }

    #[test]
    fn narrow_bands_of_a_long_tail_fall_alike() {
        // A flat four second room, rung, and heard through sixty
        // narrow bands from 200 Hz to 8 kHz: how far each falls from
        // one half second to another a second and a half on. A loop
        // that rings has bands that fall less than the rest. The
        // spread of the sixty (one standard deviation) is under
        // 1.25 dB at every size, still or wandering, which is where
        // a loop of sixteen lines and a plain mix was (0.54 to 1.24).
        for size in [0.25, 0.5, 1.0, 2.0] {
            for wander in [0.0, 0.5] {
                let (left, _) = rung(
                    RATE,
                    &Room {
                        size,
                        wander,
                        decay: [4.0; BANDS].into(),
                        ..Room::default()
                    },
                    2.5,
                );
                let falls: Vec<f64> = (0..60)
                    .map(|band| {
                        let hz = 200.0 * 40f64.powf(band as f64 / 59.0);
                        let turn = std::f64::consts::TAU * hz / RATE as f64;
                        let alpha = turn.sin() / 60.0;
                        let (b0, a1, a2) = (
                            alpha / (1.0 + alpha),
                            -2.0 * turn.cos() / (1.0 + alpha),
                            (1.0 - alpha) / (1.0 + alpha),
                        );
                        let (mut z, mut early, mut late) = ([0.0f64; 2], 0.0f64, 0.0f64);
                        for (i, x) in left.iter().enumerate() {
                            let y = b0 * *x as f64 + z[0];
                            z[0] = -a1 * y + z[1];
                            z[1] = -b0 * *x as f64 - a2 * y;
                            match i as f32 / RATE {
                                t if (0.5..1.0).contains(&t) => early += y * y,
                                t if (2.0..2.5).contains(&t) => late += y * y,
                                _ => {}
                            }
                        }
                        10.0 * (early / late).log10()
                    })
                    .collect();
                let mean = falls.iter().sum::<f64>() / 60.0;
                let spread = (falls.iter().map(|f| (f - mean).powi(2)).sum::<f64>() / 60.0).sqrt();
                assert!(spread < 1.25, "size {size}, wander {wander}: {spread} dB");
            }
        }
    }

    #[test]
    fn at_any_rate_a_host_may_try_the_room_is_set_and_rings() {
        // clap-validator runs a plugin at 1 kHz and at 768 kHz. At
        // 1 kHz the five pitches have exactly the room they need,
        // and a hair of rounding once left less: found on
        // Stillroom's Windows run on 3 December.
        for rate in [1000.0, 2000.0, 8000.0, 11_025.0, 384_000.0, 768_000.0] {
            for size in [0.25, 2.0] {
                let mut reverb = Reverb::new(rate);
                for decay in [
                    Decay::default(),
                    Decay::at(&[(31.5, 2.0); MOST]),
                    Decay::at(&[(20_000.0, 2.0); MOST]),
                ] {
                    reverb.set(&Room {
                        size,
                        decay,
                        ..Room::default()
                    });
                    for i in 0..2000 {
                        let (l, r) = reverb.next(if i == 0 { 1.0 } else { 0.0 }, 0.0);
                        assert!(l.is_finite() && r.is_finite(), "{rate}, size {size}");
                    }
                }
            }
        }
    }

    // The power of a stretch of both sides, in dB.
    fn power_db(sound: &(Vec<f32>, Vec<f32>), from: f32, to: f32) -> f64 {
        let part = (from * RATE) as usize..(to * RATE) as usize;
        let sum: f64 = [&sound.0, &sound.1]
            .iter()
            .flat_map(|side| &side[part.clone()])
            .map(|x| (*x as f64).powi(2))
            .sum();
        10.0 * (sum + 1e-30).log10()
    }

    #[test]
    fn a_near_sound_has_its_first_echoes_over_a_lower_room() {
        let at = |distance: f32| {
            let room = Room {
                distance,
                ..Room::default()
            };
            rung(RATE, &room, 1.0)
        };
        let first = |sound: &(Vec<f32>, Vec<f32>)| power_db(sound, 0.0, 0.05);
        let after = |sound: &(Vec<f32>, Vec<f32>)| power_db(sound, 0.15, 1.0);
        let mut last = f64::MIN;
        for distance in [1.0, 0.75, 0.5, 0.25, 0.0] {
            let sound = at(distance);
            let over = first(&sound) - after(&sound);
            assert!(over > last + 1.5, "{distance}: {over} dB after {last}");
            last = over;
        }
        let (far, near) = (at(1.0), at(0.0));
        let lower = after(&near) - after(&far);
        assert!((-15.0..-12.0).contains(&lower), "the room is {lower} dB");
        // The first echoes of the two sides are unlike.
        let part = 0..(0.05 * RATE) as usize;
        let sum =
            |a: &[f32], b: &[f32]| -> f64 { a.iter().zip(b).map(|(a, b)| (a * b) as f64).sum() };
        let (l, r) = (&near.0[part.clone()], &near.1[part]);
        let alike = sum(l, r) / (sum(l, l) * sum(r, r)).sqrt();
        assert!(alike.abs() < 0.3, "alike by {alike}");
    }

    // How much of a room's power is in its sides from 80 ms on, and how
    // loud it is in all, an octave at a time.
    fn sided(room: &Room, hz: f32) -> (f64, f64) {
        let (l, r) = rung(RATE, room, 2.0);
        let part = |of: &dyn Fn(f32, f32) -> f32| -> f64 {
            let x: Vec<f32> = l.iter().zip(&r).map(|(l, r)| of(*l, *r)).collect();
            let mut band = [crate::Svf::new(RATE); 2];
            band.iter_mut().for_each(|f| f.set(hz, 1.4));
            let x = x
                .iter()
                .map(|x| band.iter_mut().fold(*x, |x, f| f.next(x).band));
            x.skip(3840).map(|x| (x as f64).powi(2)).sum()
        };
        let mid = part(&|l, r| 0.5 * (l + r));
        let side = part(&|l, r| 0.5 * (l - r));
        (side / (mid + side), 10.0 * (mid + side).log10())
    }

    #[test]
    fn a_room_is_as_narrow_in_the_lows_as_it_is_asked_and_no_quieter() {
        let plain = Room::default();
        for lows in [0.0f32, 0.4] {
            let narrow = Room {
                lows,
                lows_under: 400.0,
                ..plain
            };
            for hz in [50.0, 100.0, 200.0, 400.0, 800.0, 1600.0, 6400.0] {
                let (was, loud) = sided(&plain, hz);
                let (is, still) = sided(&narrow, hz);
                // What two stages leave of the sides there.
                let over = (hz as f64 / 400.0).powi(2);
                let left = ((over + lows as f64) / (1.0 + over)).powi(2);
                let wanted = was * left;
                assert!((is - wanted).abs() < 0.09, "{hz} Hz: {is} for {wanted}");
                assert!((still - loud).abs() < 1.5, "{hz} Hz: {still} for {loud} dB");
            }
        }
        let mono = Room {
            lows: 0.0,
            lows_under: 400.0,
            ..plain
        };
        let (lows, _) = sided(&mono, 50.0);
        assert!(lows < 0.01, "{lows}");
    }

    #[test]
    fn a_room_with_no_width_is_the_same_on_both_sides_and_as_loud() {
        for style in Style::ALL {
            let room = |wide: f32| Room {
                wide,
                style,
                shape: Some(Shape::Box),
                distance: 0.3,
                ..Room::default()
            };
            let (l, r) = rung(RATE, &room(0.0), 1.0);
            let apart = l.iter().zip(&r).map(|(l, r)| (l - r).abs());
            let most = l.iter().fold(0.0f32, |most, x| most.max(x.abs()));
            assert!(
                apart.fold(0.0, f32::max) < 1e-6 * most.max(1.0),
                "{style:?}"
            );
            for hz in [200.0, 2000.0] {
                let (whole, half) = (sided(&room(1.0), hz), sided(&room(0.7), hz));
                assert!(
                    half.0 < 0.75 * whole.0,
                    "{style:?} {hz}: {half:?} {whole:?}"
                );
                let off = sided(&room(0.0), hz).1 - whole.1;
                assert!(off.abs() < 2.0, "{style:?} at {hz} Hz is {off} dB off");
            }
        }
    }

    #[test]
    fn a_recordings_echoes_are_as_wide_as_they_were_however_narrow_the_room() {
        let mut echoes = [vec![0.0f32; 4000], vec![0.0; 4000]];
        (echoes[0][300], echoes[1][700]) = (0.5, -0.5);
        let first = FirstEchoes::new(echoes, [0.0; TONES]).unwrap();
        let rung = |wide: f32| {
            let mut reverb = Reverb::new(RATE).with_echoes();
            reverb.set_echoes(Some(&first));
            rung_in(
                reverb,
                RATE,
                &Room {
                    wide,
                    ..Room::default()
                },
                0.02,
            )
        };
        let (whole, none) = (rung(1.0), rung(0.0));
        let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
        assert!(same(&whole.0[..320], &none.0[..320]));
        assert!(same(&whole.1[..720], &none.1[..720]));
    }

    #[test]
    fn a_room_whose_width_is_moved_as_it_rings_does_not_click() {
        // As with the distance: a low note, and what is over 5 kHz in it.
        let top = |throws: bool| {
            let mut reverb = Reverb::new(RATE);
            let mut high = [crate::Svf::new(RATE); 2];
            high.iter_mut().for_each(|f| f.set(5000.0, 0.7));
            (0..RATE as usize * 2)
                .map(|i| {
                    if throws && i > 48_000 && i % 4800 == 0 {
                        let on = i / 4800 % 2 == 0;
                        reverb.set(&Room {
                            wide: if on { 1.0 } else { 0.2 },
                            lows: if on { 1.0 } else { 0.0 },
                            lows_under: if on { 100.0 } else { 900.0 },
                            ..Room::default()
                        });
                    }
                    let x = (i as f32 * 80.0 * std::f32::consts::TAU / RATE).sin() * 0.5;
                    let y = reverb.next(x, x).1;
                    high.iter_mut().fold(y, |y, f| f.next(y).high).abs()
                })
                .skip(48_000)
                .fold(0.0f32, f32::max)
        };
        let (still, moved) = (top(false), top(true));
        assert!(moved < still + 0.001, "{moved} against {still}");
    }

    #[test]
    fn a_moved_distance_does_not_click() {
        // A low note, and what is over 5 kHz in it while the distance
        // is thrown from end to end.
        let top = |throws: bool| {
            let mut reverb = Reverb::new(RATE);
            let mut high = [crate::Svf::new(RATE); 2];
            high.iter_mut().for_each(|f| f.set(5000.0, 0.7));
            (0..RATE as usize * 2)
                .map(|i| {
                    if throws && i > 48_000 && i % 4800 == 0 {
                        reverb.set(&Room {
                            distance: (i / 4800 % 2) as f32,
                            ..Room::default()
                        });
                    }
                    let x = (i as f32 * 80.0 * std::f32::consts::TAU / RATE).sin() * 0.5;
                    let (l, _) = reverb.next(x, x);
                    let y = high.iter_mut().fold(l, |x, f| f.next(x).high);
                    if i > 48_000 { y.abs() } else { 0.0 }
                })
                .fold(0.0f32, f32::max)
        };
        let (still, thrown) = (top(false), top(true));
        assert!(thrown < still + 0.0005, "{thrown}, and still {still}");
    }

    // A second of noise at `level`, then silence: what a room is turned
    // by at every sample.
    fn made_way(way: Way, level: f32, rate: f32) -> Vec<f32> {
        let mut scatter = Scatter(5);
        let mut makes = MakeWay::new(rate);
        makes.set(way);
        (0..(rate * 3.0) as usize)
            .map(|i| {
                let x = match i < rate as usize {
                    true => (scatter.next() * 2.0 - 1.0) * level,
                    false => 0.0,
                };
                makes.next(x, x)
            })
            .collect()
    }

    #[test]
    fn with_nothing_asked_no_way_is_made() {
        assert!(
            made_way(Way::default(), 0.5, RATE)
                .iter()
                .all(|gain| *gain == 1.0)
        );
    }

    #[test]
    fn a_room_is_down_while_the_sound_is_there_and_back_after_it() {
        for rate in [44_100.0, 96_000.0] {
            let way = Way {
                duck_db: 12.0,
                back_ms: 200.0,
                gate_ms: 0.0,
            };
            let db = |gains: &[f32], secs: f32| 20.0 * gains[(secs * rate) as usize].log10();
            let (loud, quiet) = (made_way(way, 0.5, rate), made_way(way, 0.005, rate));
            for gains in [&loud, &quiet] {
                assert!(
                    (-12.0..-8.0).contains(&db(gains, 0.9)),
                    "{}",
                    db(gains, 0.9)
                );
                assert!(db(gains, 1.1) < -4.0, "at once: {}", db(gains, 1.1));
                assert!(db(gains, 2.2) > -0.3, "after: {}", db(gains, 2.2));
            }
            // A quiet take is treated as a loud one is.
            let apart = (0..loud.len())
                .map(|i| (loud[i] - quiet[i]).abs())
                .fold(0.0, f32::max);
            assert!(apart < 0.02, "{apart}");
        }
    }

    #[test]
    fn a_low_note_that_dies_as_a_string_does_is_there_until_it_stops() {
        // 40 Hz falling 20 dB a second for two seconds, then stopped:
        // the gate does not shut on it, nor flutter at each turn of
        // the wave, until 100 ms after it has.
        let mut makes = MakeWay::new(RATE);
        makes.set(Way {
            gate_ms: 100.0,
            ..Way::default()
        });
        let gains: Vec<f32> = (0..RATE as usize * 3)
            .map(|i| {
                let at = i as f32 / RATE;
                let x = match at < 2.0 {
                    true => (at * 40.0 * std::f32::consts::TAU).sin() * 10f32.powf(-at) * 0.5,
                    false => 0.0,
                };
                makes.next(x, x)
            })
            .collect();
        let least = |from: f32, to: f32| {
            gains[(from * RATE) as usize..(to * RATE) as usize]
                .iter()
                .fold(1.0f32, |a, b| a.min(*b))
        };
        assert!(least(0.0, 2.05) == 1.0, "{}", least(0.0, 2.05));
        assert!(gains[(2.5 * RATE) as usize] < 0.001);
    }

    #[test]
    fn a_gate_holds_a_room_open_and_then_shuts_it() {
        for rate in [44_100.0, 96_000.0] {
            let way = Way {
                gate_ms: 300.0,
                ..Way::default()
            };
            let gains = made_way(way, 0.5, rate);
            let at = |secs: f32| gains[(secs * rate) as usize];
            assert!(
                at(0.5) > 0.999 && at(1.25) > 0.999,
                "{} {}",
                at(0.5),
                at(1.25)
            );
            assert!(at(1.6) < 0.002, "shut: {}", at(1.6));
            // It shuts over some ms and not at a stroke.
            let steepest = gains
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).abs())
                .fold(0.0, f32::max);
            assert!(steepest < 0.03, "{steepest}");
        }
    }

    #[test]
    fn no_line_of_an_impossible_room_ever_gains() {
        // Every corner of time at five points, a tenth of a second
        // beside thirty, in rooms small to largest: what a line gives
        // is never more than went in, at any pitch, met or not.
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for corner in 0..32u32 {
                for size in [0.25, 1.0, 2.0] {
                    let decay: [f32; BANDS] =
                        std::array::from_fn(|k| if corner >> k & 1 == 1 { 30.0 } else { 0.1 });
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        size,
                        decay: decay.into(),
                        ..Room::default()
                    });
                    for step in 0..=200 {
                        let hz = 5.0 * 4000f64.powf(step as f64 / 200.0);
                        let turn = turn(hz, reverb.rate);
                        for loss in reverb.losses.iter() {
                            let gives = loss.db_of(turn);
                            assert!(
                                gives < 0.0,
                                "{rate}, size {size}, {decay:?}: {gives} dB at {hz} Hz"
                            );
                        }
                    }
                }
            }
        }
    }

    // Rooms that are dear to work out: five points, ten, ten with narrow
    // ones that no way can hold, and one alone.
    fn dear() -> Vec<Decay> {
        let ten = |wide: &dyn Fn(usize) -> f32| -> Vec<Point> {
            (0..MOST)
                .map(|k| Point {
                    hz: 40.0 * 1.9f32.powi(k as i32),
                    secs: [2.0, 0.6, 3.0][k % 3],
                    wide: wide(k),
                    stands: Stands::Bell,
                })
                .collect()
        };
        vec![
            [3.0, 1.0, 2.0, 0.7, 1.4].into(),
            Decay::of(&ten(&|_| 0.0)),
            Decay::of(&ten(&|k| [0.0, 0.5, 4.0][k % 3])),
            Decay::of(&ten(&|_| 0.3)),
            Decay::at(&[(1000.0, 1.7)]),
        ]
    }

    #[test]
    fn a_room_moved_while_it_sounds_comes_to_what_one_that_began_so_is() {
        for rate in [48_000.0, 96_000.0] {
            let mut reverb = Reverb::new(rate);
            let mut scatter = Scatter(5);
            let mut sound = |reverb: &mut Reverb, secs: f32| {
                for _ in 0..(rate * secs) as usize {
                    let x = scatter.next() - 0.5;
                    let (l, r) = reverb.next(x, -x);
                    assert!(l.abs() < 8.0 && r.abs() < 8.0, "{l} {r}");
                }
            };
            sound(&mut reverb, 0.3);
            for (n, decay) in dear().into_iter().enumerate() {
                for (style, size) in [
                    (Style::Clean, 1.0),
                    (Style::Clean, 0.4),
                    (Style::Plate, 1.0),
                ] {
                    let room = Room {
                        decay,
                        size,
                        style,
                        ..Room::default()
                    };
                    // Others on the way there, none of which it stops at.
                    for away in dear() {
                        reverb.set(&Room {
                            decay: away,
                            ..room
                        });
                        sound(&mut reverb, 0.0004);
                    }
                    reverb.set(&room);
                    sound(&mut reverb, 0.2);
                    let mut fresh = Reverb::new(rate);
                    fresh.set(&room);
                    let told = |reverb: &Reverb| {
                        reverb
                            .losses
                            .map(|loss| (loss.gain, loss.used, loss.filters))
                    };
                    assert!(
                        told(&reverb) == told(&fresh),
                        "{rate}, room {n}, {style:?}, size {size}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_moved_time_is_there_within_hundredths_of_a_second() {
        let took = |decay: &Decay| {
            let mut reverb = Reverb::new(RATE);
            reverb.next(0.1, 0.1);
            reverb.set(&Room {
                decay: *decay,
                ..Room::default()
            });
            let mut n = 0;
            while reverb.fit.is_on() {
                reverb.next(0.0, 0.0);
                n += 1;
            }
            assert!(n > 0, "{decay:?}: all at once");
            let fit = &reverb.fit;
            (n as f32 / RATE, fit.eased.is_some() || HOLDS[fit.way].off)
        };
        // Rooms drawn by chance, times from a third of a second to nine:
        // five points and ten, and ten of which half are narrow. One that
        // cannot be had as it was asked takes longer: it is tried again with
        // some of its points off the line, and then the nearest to it that
        // can be had is looked for.
        let mut scatter = Scatter(41);
        for (count, narrow, most, looked_for) in [
            (5, 0.0, 0.012, 0.06),
            (MOST, 0.0, 0.02, 0.13),
            (MOST, 0.5, 0.08, 0.3),
        ] {
            let all: Vec<(f32, bool)> = (0..200)
                .map(|_| {
                    let points: Vec<Point> = (0..count)
                        .map(|k| Point {
                            hz: 30.0 * 2f32.powf(9.0 * (k as f32 + scatter.next()) / count as f32),
                            secs: 0.33 * 27f32.powf(scatter.next()),
                            wide: match scatter.next() < narrow {
                                true => 0.25 * 16f32.powf(scatter.next()),
                                false => 0.0,
                            },
                            stands: Stands::Bell,
                        })
                        .collect();
                    took(&Decay::of(&points))
                })
                .collect();
            for (eased, most) in [(false, most), (true, looked_for)] {
                let of: Vec<f32> = all.iter().filter(|a| a.1 == eased).map(|a| a.0).collect();
                let slowest = of.iter().fold(0.0, |a: f32, b| a.max(*b));
                println!(
                    "{count}, {narrow} narrow, {eased}: {} at most {slowest}",
                    of.len()
                );
                assert!(slowest < most, "{count} points, {eased}: {slowest} s");
            }
        }
    }

    #[test]
    fn a_reset_has_the_room_that_was_asked_for_from_the_first_sample() {
        let mut reverb = Reverb::new(RATE);
        reverb.next(0.1, 0.1);
        let room = Room {
            decay: dear()[2],
            ..Room::default()
        };
        reverb.set(&room);
        reverb.reset();
        let mut fresh = Reverb::new(RATE);
        fresh.set(&room);
        fresh.reset();
        for i in 0..4800 {
            let x = if i == 0 { 1.0 } else { 0.0 };
            assert_eq!(reverb.next(x, x), fresh.next(x, x), "at {i}");
        }
    }

    #[test]
    fn a_room_thrown_between_its_extremes_while_it_rings_stays_a_number() {
        // Found by Kit Room, whose five times are five settings a host
        // may throw anywhere at once: a room full of sound, set from
        // one impossible shape to another, once put out something
        // that was not a number. Every corner of size and time, one
        // after another, with noise going in throughout.
        let mut scatter = Scatter(11);
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut reverb = Reverb::new(rate);
            let mut loudest = 0.0f32;
            for turn in 0..96u32 {
                let end = |bit: u32| {
                    if (turn * 37 + turn / 3) >> bit & 1 == 1 {
                        30.0
                    } else {
                        0.1
                    }
                };
                reverb.set(&Room {
                    size: if turn % 3 == 0 { 2.0 } else { 0.25 },
                    decay: [end(0), end(1), end(2), end(3), end(4)].into(),
                    wander: (turn % 2) as f32,
                    distance: (turn % 5) as f32 / 4.0,
                    frozen: turn % 7 == 6,
                    ..Room::default()
                });
                for _ in 0..2400 {
                    let x = scatter.next() * 2.0 - 1.0;
                    let (l, r) = reverb.next(x, -x);
                    assert!(
                        l.is_finite() && r.is_finite(),
                        "{rate} Hz, turn {turn}: not a number"
                    );
                    loudest = loudest.max(l.abs()).max(r.abs());
                }
            }
            // And never louder than a room can be: what goes in is
            // spread over the lines, and no line gains.
            assert!(loudest < 32.0, "{rate} Hz: as loud as {loudest}");
        }
    }

    // Every rate a host is likely to run at, played and rendered: at
    // the room's own rate, a half of it and a quarter.
    fn rooms() -> impl Iterator<Item = (String, f32, fn(f32) -> Reverb)> {
        [44_100.0, 48_000.0, 88_200.0, 96_000.0, 176_400.0, 192_000.0]
            .into_iter()
            .flat_map(|rate| {
                [
                    ("playing", Reverb::new as fn(f32) -> Reverb),
                    ("rendering", Reverb::whole),
                ]
                .map(|(how, made)| (format!("{rate} {how}"), rate, made))
            })
    }

    fn bits((left, right): (f32, f32)) -> (u32, u32) {
        (left.to_bits(), right.to_bits())
    }

    #[test]
    fn with_no_predelay_the_room_is_the_room_to_the_last_bit() {
        // `begun` is the room with no predelay before it at all. Set,
        // moved, frozen, let go and reset, the room through a predelay
        // of nought gives the very same bits, a render's as many samples
        // on as it waits, with nothing let in while it is frozen.
        for (name, rate, made) in rooms() {
            let (mut whole, mut bare) = (made(rate), made(rate));
            let held = whole.predelay.held;
            let mut waiting = std::collections::VecDeque::from(vec![(0.0, 0.0); held]);
            whole.set_predelay(0.0);
            let mut scatter = Scatter(5);
            let second = rate as usize;
            for i in 0..second {
                if i % 512 == 0 {
                    let share = i as f32 / rate;
                    let room = Room {
                        size: if share > 0.3 { 1.5 } else { 0.7 },
                        frozen: (0.5..0.7).contains(&share),
                        ..Room::default()
                    };
                    whole.set(&room);
                    bare.set(&room);
                    whole.set_predelay(0.0);
                }
                if i == second * 9 / 10 {
                    whole.reset();
                    bare.reset();
                    waiting.iter_mut().for_each(|x| *x = (0.0, 0.0));
                }
                let (x, y) = (scatter.next() - 0.5, scatter.next() - 0.5);
                waiting.push_back(match held > 0 && whole.frozen {
                    true => (0.0, 0.0),
                    false => (x, y),
                });
                let (l, r) = waiting.pop_front().unwrap();
                let (a, b) = (whole.next(x, y), bare.begun(l, r));
                assert_eq!(bits(a), bits(b), "{name}: sample {i}");
            }
        }
    }

    #[test]
    fn the_predelay_holds_the_room_back_by_what_it_says_to_the_sample() {
        // The room as it would be had the sound come that much later,
        // to the last bit, at every rate: the nearest whole sample of
        // the host's, whatever rate the room runs at inside.
        for (name, rate, made) in rooms() {
            for ms in [0.02, 1.0, 20.0, 123.4, PREDELAY_MS] {
                let (mut set, mut bare) = (made(rate), made(rate));
                let asked = (ms as f64 * 0.001 * rate as f64).round() as usize;
                let late = asked + set.predelay.held;
                set.set_predelay(ms);
                let mut scatter = Scatter(9);
                let sound: Vec<(f32, f32)> = (0..rate as usize / 2)
                    .map(|_| (scatter.next() - 0.5, scatter.next() - 0.5))
                    .collect();
                for (i, (x, y)) in sound.iter().enumerate() {
                    let (l, r) = match i < late {
                        true => (0.0, 0.0),
                        false => sound[i - late],
                    };
                    let (a, b) = (set.next(*x, *y), bare.begun(l, r));
                    assert_eq!(bits(a), bits(b), "{name}, {ms} ms: sample {i}");
                }
            }
        }
    }

    #[test]
    fn a_predelay_out_of_range_or_not_a_number_is_brought_within_it() {
        for (asked, held) in [
            (-5.0, 0.0),
            (1e9, PREDELAY_MS),
            (f32::INFINITY, PREDELAY_MS),
            (f32::NAN, 0.0),
        ] {
            let (mut out, mut within) = (Reverb::new(RATE), Reverb::new(RATE));
            out.set_predelay(asked);
            within.set_predelay(held);
            let mut heard = 0.0f32;
            for i in 0..(RATE * 0.6) as usize {
                let x = if i == 0 { 1.0 } else { 0.0 };
                let (a, b) = (out.next(x, x), within.next(x, x));
                assert_eq!(bits(a), bits(b), "{asked}: sample {i}");
                if i == (RATE * 0.25) as usize {
                    assert_eq!(heard > 0.0, held == 0.0, "{asked}: {heard} by 250 ms");
                }
                heard = heard.max(a.0.abs());
            }
        }
    }

    // How far over 5 kHz a room answers a low note while its predelay
    // is moved by `at`, block by block, as a share of the note: a
    // click is as loud up there as anywhere, and the note is not
    // there at all. The first half second is the note coming in, which
    // is left out.
    fn clicks(rate: f32, made: fn(f32) -> Reverb, at: impl Fn(f32) -> f32) -> f32 {
        let mut reverb = made(rate);
        reverb.set(&Room {
            wander: 0.0,
            ..Room::default()
        });
        reverb.set_predelay(at(0.0));
        let mut highs = [crate::Svf::new(rate); 6];
        highs.iter_mut().for_each(|f| f.set(5_000.0, 0.707));
        let (mut most, mut note) = (0.0f32, 0.0f32);
        for i in 0..(rate * 2.0) as usize {
            let t = i as f32 / rate;
            if i % 64 == 0 {
                reverb.set_predelay(at(t));
            }
            // Eased in, so that its start is no click either.
            let x = (t * 4.0).min(1.0).powi(2)
                * (std::f64::consts::TAU * 233.0 * i as f64 / rate as f64).sin() as f32;
            let (l, _) = reverb.next(x, x);
            let high = highs.iter_mut().fold(l, |x, f| f.next(x).high);
            if t > 0.8 {
                most = most.max(high.abs());
                note = note.max(l.abs());
            }
        }
        20.0 * (most / note).log10()
    }

    #[test]
    fn a_predelay_moved_while_a_note_sounds_does_not_click() {
        type Moves = (&'static str, fn(f32) -> f32);
        let moves: [Moves; 5] = [
            ("up", |t| if t < 1.0 { 0.0 } else { 137.0 }),
            ("down", |t| if t < 1.0 { 137.0 } else { 0.0 }),
            ("a hair", |t| if t < 1.0 { 20.0 } else { 21.3 }),
            // Dragged, and thrown about faster than it can follow.
            ("dragged", |t| 250.0 * (t - 0.9).clamp(0.0, 1.0)),
            ("thrown", |t| ((t * 97.0) as usize * 89 % 251) as f32),
        ];
        for (name, rate, made) in rooms() {
            let still = clicks(rate, made, |_| 60.0);
            for (how, at) in moves {
                let heard = clicks(rate, made, at);
                assert!(
                    heard < -100.0,
                    "{name}, {how}: {heard} dB over 5 kHz, {still} still"
                );
            }
        }
    }

    #[test]
    fn a_predelay_moved_while_a_note_sounds_does_not_bend_its_pitch() {
        // From 20 ms to 180, of a note that comes round every 4 ms: it
        // is the same sample of the note at both, so a move that goes
        // from one straight to the other cannot be told from none. One
        // that slides there reads the note faster or slower on the
        // way, and is far off.
        for (name, rate, made) in rooms() {
            let (mut moved, mut left) = (made(rate), made(rate));
            moved.set_predelay(20.0);
            left.set_predelay(20.0);
            let mut worst = 0.0f32;
            for i in 0..rate as usize {
                if i == rate as usize / 2 {
                    moved.set_predelay(180.0);
                }
                let turn = 250.0 * i as f64 / rate as f64;
                let x = (std::f64::consts::TAU * turn.fract()).sin() as f32;
                let (a, b) = (moved.next(x, x), left.next(x, x));
                worst = worst.max((a.0 - b.0).abs()).max((a.1 - b.1).abs());
            }
            assert!(worst < 2e-3, "{name}: off by up to {worst}");
        }
    }

    #[test]
    fn a_moved_predelay_settles_exactly_where_it_was_sent() {
        // However it was thrown about, a tenth of a second after it is
        // let go it is what it says, to the sample.
        let mut reverb = Reverb::new(RATE);
        let late = (RATE * 0.05) as usize;
        for i in 0..(RATE * 0.5) as usize {
            if i % 64 == 0 {
                reverb.set_predelay((i % 241) as f32);
            }
            reverb.next(0.0, 0.0);
        }
        reverb.set_predelay(50.0);
        let mut bare = Reverb::new(RATE);
        (0..(RATE * 0.5) as usize).for_each(|_| {
            bare.begun(0.0, 0.0);
        });
        let click = (RATE * 0.1) as usize;
        let mut heard = false;
        for i in 0..(RATE * 0.6) as usize {
            let at = |when: usize| if i == when { 1.0 } else { 0.0 };
            let (x, y) = (at(click), at(click + late));
            let (a, b) = (reverb.next(x, x), bare.begun(y, y));
            assert_eq!(bits(a), bits(b), "sample {i}");
            heard |= a.0 != 0.0;
        }
        assert!(heard);
    }

    #[test]
    fn frozen_nothing_that_was_played_waits_in_the_predelay_to_come_in_later() {
        // Loud while the room is frozen, then let go in silence: with
        // 200 ms of predelay the last of it would come in then.
        for (name, rate, made) in rooms() {
            let ring = |loud: f32| {
                let mut reverb = made(rate);
                reverb.set_predelay(200.0);
                let mut scatter = Scatter(13);
                (0..rate as usize)
                    .map(|i| {
                        let t = i as f32 / rate;
                        if i % 480 == 0 {
                            reverb.set(&Room {
                                frozen: (0.4..0.8).contains(&t),
                                ..Room::default()
                            });
                        }
                        let x = scatter.next() - 0.5;
                        let x = match t {
                            t if t < 0.3 => x,
                            t if (0.5..0.7).contains(&t) => x * loud,
                            _ => 0.0,
                        };
                        bits(reverb.next(x, -x))
                    })
                    .collect::<Vec<_>>()
            };
            assert!(ring(0.0) == ring(4.0), "{name}: what was played came in");
        }
    }

    #[test]
    fn a_reset_empties_the_predelay_and_leaves_it_where_it_was_set() {
        for (name, rate, made) in rooms() {
            let (mut used, mut fresh) = (made(rate), made(rate));
            let mut scatter = Scatter(17);
            used.set_predelay(10.0);
            for _ in 0..rate as usize / 2 {
                used.next(scatter.next() - 0.5, scatter.next() - 0.5);
            }
            // Moved, and reset before the move is made.
            used.set_predelay(200.0);
            used.reset();
            fresh.set_predelay(200.0);
            let mut heard = false;
            for i in 0..rate as usize / 2 {
                let x = if i == 100 { 1.0 } else { 0.0 };
                let (a, b) = (used.next(x, x), fresh.next(x, x));
                assert_eq!(bits(a), bits(b), "{name}: sample {i}");
                assert!(i > rate as usize / 5 || a == (0.0, 0.0), "{name}: {i}");
                heard |= a.0 != 0.0;
            }
            assert!(heard, "{name}: nothing came");
        }
    }

    fn styled(style: Style) -> Room {
        Room {
            style,
            ..Room::default()
        }
    }

    #[test]
    fn in_every_style_the_room_falls_in_the_times_asked() {
        let asked = [2.4, 2.2, 2.0, 1.5, 0.8];
        for style in Style::ALL {
            for wander in [0.0, 1.0] {
                let room = Room {
                    decay: asked.into(),
                    wander,
                    ..styled(style)
                };
                let (left, _) = rung(RATE, &room, 3.5);
                for (hz, want) in DECAY_AT.into_iter().zip(asked) {
                    // What a style leaves out it cannot let ring.
                    if hz > 8000.0 && style != Style::Clean && style != Style::Plate {
                        continue;
                    }
                    let took = t60(&band(&left, RATE, hz), RATE);
                    let off = took / want - 1.0;
                    println!("{style:?} wander {wander} at {hz}: {took:.3} of {want}");
                    assert!(off.abs() < 0.12, "{style:?} at {hz}: {took} of {want}");
                }
            }
        }
    }

    // When half of what a band gives in the first `secs` has come.
    fn comes(sound: &[f32], rate: f32, hz: f32, secs: f32) -> f32 {
        let power = band(&sound[..(rate * secs) as usize], rate, hz);
        let all: f64 = power.iter().sum();
        let mut sum = 0.0;
        let half = power.iter().position(|p| {
            sum += p;
            sum > all * 0.2
        });
        half.unwrap() as f32 / rate * 1000.0
    }

    #[test]
    fn across_a_plate_the_top_comes_first_and_the_bottom_last() {
        let (plate, _) = rung(RATE, &styled(Style::Plate), 1.0);
        let at = |hz| comes(&plate, RATE, hz, 0.06);
        let (low, middle, high) = (at(125.0), at(1000.0), at(8000.0));
        println!("125 Hz {low:.1} ms, 1 kHz {middle:.1} ms, 8 kHz {high:.1} ms");
        assert!(low > middle + 4.0 && middle > high + 1.0);
    }

    #[test]
    fn a_wave_takes_as_long_across_steel_as_it_should() {
        for rate in [44_100.0f32, 48_000.0, 192_000.0] {
            let steel = Steel::new(rate);
            for lane in 0..N {
                let far = 0.45 + 1.15 * ((lane * 5) % N) as f64 / 7.0;
                // The group delay of each allpass, taken together.
                let took = |hz: f64| {
                    let w = 2.0 * PI * hz / rate as f64;
                    let late = |row: &[f32; N]| {
                        let a = row[lane] as f64;
                        (1.0 - a * a) / (1.0 + 2.0 * a * w.cos() + a * a)
                    };
                    steel.turn.iter().map(late).sum::<f64>() / rate as f64
                };
                let want = |hz: f64| far / (2.0 * (STIFF * 2.0 * PI * hz).sqrt());
                // How much later than a pitch over it each one is: all of
                // them together may be sooner or later.
                for hz in [80.0, 125.0, 250.0, 500.0] {
                    let off = (took(hz) - took(1000.0)) / (want(hz) - want(1000.0)) - 1.0;
                    assert!(off.abs() < 0.1, "{rate} lane {lane} at {hz}: {off}");
                }
            }
        }
    }

    #[test]
    fn a_plate_is_dense_from_the_first_moment() {
        let dense = |style, from: f32, to: f32| {
            let (left, _) = rung(RATE, &styled(style), 0.2);
            let at = |ms: f32| (ms * 0.001 * RATE) as usize;
            density(&left[at(from)..at(to)])
        };
        let first = |style| {
            let (left, _) = rung(RATE, &styled(style), 0.3);
            let most = left.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            let at = left.iter().position(|x| x.abs() > 0.05 * most).unwrap();
            at as f32 / RATE * 1000.0
        };
        let (plate, clean) = (first(Style::Plate), first(Style::Clean));
        println!("begins: plate {plate:.1} ms, clean {clean:.1} ms");
        assert!(plate < 10.0 && clean > 20.0);
        let now = dense(Style::Plate, 15.0, 45.0);
        println!("dense from 15 ms: {now:.2}");
        assert!(now > 0.8);
    }

    #[test]
    fn a_plate_comes_up_and_runs_level_as_a_real_one_does() {
        // An EMT 140 at its middle damping: how long it rings at the
        // room's own pitches, and how much of its first half second each
        // stretch of it has, in dB (docs/reverb.md, "Held to real
        // plates").
        const MOMENTS: [f32; 8] = [0.0, 0.01, 0.02, 0.04, 0.08, 0.16, 0.3, 0.5];
        const REAL: [f64; 7] = [-13.8, -10.8, -9.8, -8.2, -6.1, -6.4, -8.4];
        for size in [0.25f32, 0.35, 0.5, 0.7, 0.85, 1.0] {
            let room = Room {
                size,
                distance: 1.0,
                decay: [3.3, 3.1, 2.66, 1.42, 0.6].into(),
                ..styled(Style::Plate)
            };
            let (left, right) = rung(RATE, &room, 0.6);
            let power = |i: usize| (left[i] as f64).powi(2) + (right[i] as f64).powi(2);
            let short: Vec<f64> = (0..left.len() / 96)
                .map(|k| (k * 96..(k + 1) * 96).map(power).sum())
                .collect();
            let most = short.iter().copied().fold(0.0, f64::max);
            let begins = 96 * short.iter().position(|p| *p > 0.01 * most).unwrap();
            let at = |secs: f32| begins + (secs * RATE) as usize;
            let some = |from: f32, to: f32| (at(from)..at(to)).map(power).sum::<f64>();
            let ours: Vec<f64> = MOMENTS
                .windows(2)
                .map(|w| 10.0 * (some(w[0], w[1]) / some(0.0, 0.5)).log10())
                .collect();
            let off = ours.iter().zip(REAL).map(|(a, b)| (a - b).powi(2));
            let off = (off.sum::<f64>() / 7.0).sqrt();
            println!("size {size}: {off:.1} dB off, {ours:.1?}");
            assert!(off < 3.2, "size {size}: {off:.1} dB off, {ours:.1?}");
            // And nowhere thin between what comes first and the tail.
            for from in [0.0f32, 0.03, 0.06] {
                let dense = density(&left[at(from)..at(from + 0.03)]);
                println!("  from {from} s: {dense:.2}");
                assert!(dense > 0.75, "size {size}, from {from} s: {dense:.2}");
            }
        }
    }

    // How loud a stretch is from one pitch up, in dB against all of it.
    fn over(sound: &[f32], rate: f32, hz: f32) -> f64 {
        let mut high = [Svf::new(rate); 10];
        high.iter_mut().for_each(|one| one.set(hz, 0.8));
        let all: f64 = sound.iter().map(|x| (*x as f64).powi(2)).sum();
        let above: f64 = sound
            .iter()
            .map(|x| (high.iter_mut().fold(*x, |x, one| one.next(x).high) as f64).powi(2))
            .sum();
        10.0 * (above / all).log10()
    }

    #[test]
    fn an_old_box_has_no_more_top_than_it_had() {
        let level = |style, rate: f32, hz| {
            let room = Room {
                decay: [1.0; BANDS].into(),
                ..styled(style)
            };
            let (left, _) = rung(rate, &room, 0.6);
            over(&left, rate, hz)
        };
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let [seventies, clean] =
                [Style::Seventies, Style::Clean].map(|style| level(style, rate, 15_000.0));
            println!("{rate}: over 15 kHz, seventies {seventies:.1} dB, clean {clean:.1}");
            assert!(seventies < clean - 30.0, "{rate}: {seventies} {clean}");
        }
        // The later one has all there is at 44.1 kHz, and no more. What
        // `over` hears is all there from about a quarter over the pitch it
        // is given, so these are from 10 to 15 and from 15 to 19 kHz.
        let of = |hz| [Style::Eighties, Style::Clean].map(|style| level(style, 96_000.0, hz));
        let edges = [8_000.0, 12_000.0, 15_000.0].map(of);
        for (pair, from) in edges.windows(2).zip([10, 15]) {
            let between = |k: usize| {
                let [low, high] = [pair[0][k], pair[1][k]].map(|db| 10f64.powf(db / 10.0));
                10.0 * (low - high).log10()
            };
            let (eighties, clean) = (between(0), between(1));
            println!("from {from} kHz, eighties {eighties:.1} dB, clean {clean:.1}");
            assert!((eighties - clean).abs() < 2.0, "{from}: {eighties} {clean}");
        }
        let [over, clean] = of(22_500.0);
        println!("over 22.5 kHz, eighties {over:.1}, clean {clean:.1}");
        assert!(over < clean - 6.0, "{over} {clean}");
    }

    #[test]
    fn the_eighties_have_as_few_echoes_as_a_real_one_of_the_same_size_and_length() {
        // Echo density over 20 ms from so many ms after each began, in
        // recordings of a studio's digital reverb of 1986, as it came: two
        // halls of 25 and 37 m, which swell, and a plate.
        let after = [60, 100, 150, 200, 300];
        for (what, size, swell, secs, theirs) in [
            ("large hall", 1.5, 0.4, 2.2, [0.23, 0.44, 0.47, 0.64, 0.68]),
            (
                "medium hall",
                1.0,
                0.3,
                1.74,
                [0.41, 0.53, 0.61, 0.70, 0.83],
            ),
            (
                "small plate",
                0.3,
                0.0,
                1.66,
                [0.81, 0.80, 0.91, 0.88, 0.93],
            ),
        ] {
            let off = |style| {
                let room = Room {
                    size,
                    swell,
                    decay: [secs; BANDS].into(),
                    ..styled(style)
                };
                let able = Reverb::new(44_100.0).with_swell();
                let (left, _) = rung_in(able, 44_100.0, &room, 1.0);
                let most = left.iter().fold(0.0f32, |most, x| most.max(x.abs()));
                let begun = left.iter().position(|x| x.abs() > 0.01 * most).unwrap();
                let ms = |ms: usize| begun + ms * 441 / 10;
                let all = after.map(|at| density(&left[ms(at)..ms(at + 20)]));
                println!("{what}, {style:?}: {all:.2?} against {theirs:?}");
                let off = all.iter().zip(theirs).map(|(ours, theirs)| ours - theirs);
                off.sum::<f32>() / after.len() as f32
            };
            let (eighties, clean) = (off(Style::Eighties), off(Style::Clean));
            assert!(eighties.abs() < 0.12, "{what}: {eighties} on average");
            assert!(clean > eighties.abs() + 0.03, "{what}: clean {clean}");
        }
    }

    #[test]
    fn the_seventies_have_the_grain_of_their_converters_and_are_silent_in_silence() {
        for (x, want) in [(0.0f32, 0.0), (1.0, 1.0), (0.3, 0.3), (-0.01, -0.01)] {
            assert!((worded(x) - want).abs() <= 0.5 / 2048.0 * x.abs().max(0.125) * 2.0);
        }
        // How far under a tone what is made of it is.
        for level in [0.9f32, 0.3, 0.1] {
            let (mut own, mut made) = (0.0f64, 0.0f64);
            for i in 0..48_000 {
                let x = level * (i as f32 * 0.071_3).sin();
                own += (x as f64).powi(2);
                made += ((worded(x) - x) as f64).powi(2);
            }
            let db = 10.0 * (made / own).log10();
            println!("at {level}: {db:.1} dB");
            assert!((-90.0..-66.0).contains(&db), "{db}");
        }
        let mut reverb = Reverb::new(RATE);
        reverb.set(&styled(Style::Seventies));
        for _ in 0..48_000 {
            assert_eq!(reverb.next(0.0, 0.0), (0.0, 0.0));
        }
    }

    // How much of a held tone's room is more than about 5 Hz off its
    // pitch, in dB, once it is well under way.
    fn bent(style: Style, wander: f32) -> f64 {
        let mut reverb = Reverb::new(RATE);
        reverb.set(&Room {
            wander,
            ..styled(style)
        });
        let (mut held, mut all) = (0.0f64, 0.0f64);
        let (mut c, mut s) = (0.0f64, 0.0f64);
        for i in 0..5 * 48_000 {
            let turn = 2.0 * PI * 1000.0 * i as f64 / RATE as f64;
            let x = 0.25 * turn.sin() as f32;
            let y = reverb.next(x, x).0 as f64;
            if i < 3 * 48_000 {
                continue;
            }
            (c, s, all) = (c + y * turn.cos(), s + y * turn.sin(), all + y * y);
            if (i + 1) % 4800 == 0 {
                held += 2.0 * (c * c + s * s) / 4800.0;
                (c, s) = (0.0, 0.0);
            }
        }
        10.0 * ((all - held).max(1e-12) / all).log10()
    }

    #[test]
    fn the_old_boxes_bend_far_more_than_a_clean_room_and_not_at_all_when_told_not_to() {
        let clean = bent(Style::Clean, 0.5);
        // The later one keeps nearly still half way, as a real one did.
        let half = bent(Style::Eighties, 0.5);
        println!("half way the eighties {half:.1} dB");
        assert!(half < bent(Style::Eighties, 1.0) - 6.0, "{half}");
        for (style, wander) in [(Style::Seventies, 0.5), (Style::Eighties, 1.0)] {
            let (moved, still) = (bent(style, wander), bent(style, 0.0));
            println!("{style:?}: {moved:.1} dB moved, {still:.1} still, clean {clean:.1}");
            assert!(moved > clean + 6.0, "{style:?}: {moved} against {clean}");
            assert!(still < -60.0, "{style:?}: {still}");
        }
    }

    #[test]
    fn a_change_of_style_or_shape_does_not_click_whatever_the_rate() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            // The steepest step of a low tone's room, from one to the
            // other half way.
            let step = |first: &Room, then: &Room| {
                let mut reverb = Reverb::new(rate);
                reverb.set(first);
                let (mut last, mut worst) = (0.0f32, 0.0f32);
                for i in 0..(1.4 * rate) as usize {
                    if i == (0.5 * rate) as usize {
                        reverb.set(then);
                    }
                    // Faded in, so that what it is held to is the tone.
                    let along = (i as f32 / (0.1 * rate)).min(1.0);
                    let x = (i as f32 * 2.0 * std::f32::consts::PI * 150.0 / rate).sin();
                    let y = reverb.next(0.3 * along * x, 0.3 * along * x).0;
                    worst = worst.max((y - last).abs());
                    last = y;
                }
                worst
            };
            let clean = Room::default();
            let walled = Room {
                shape: Some(Shape::Fan),
                ..clean
            };
            let olds = [Style::Plate, Style::Seventies, Style::Eighties].map(styled);
            for room in olds.iter().chain([&walled]) {
                let still = step(&clean, &clean).max(step(room, room));
                let moved = step(&clean, room).max(step(room, &clean));
                assert!(
                    moved < 1.5 * still,
                    "{rate} {:?}: {moved} of {still}",
                    room.style
                );
            }
        }
    }

    #[test]
    fn through_every_style_and_back_a_room_is_what_it_was() {
        let mut reverb = Reverb::new(96_000.0);
        let click = |reverb: &mut Reverb| -> Vec<(f32, f32)> {
            reverb.reset();
            (0..48_000)
                .map(|i| reverb.next(if i == 0 { 1.0 } else { 0.0 }, 0.0))
                .collect()
        };
        for shape in [None, Some(Shape::Long)] {
            let first = Style::ALL.map(|style| {
                reverb.set(&Room {
                    shape,
                    ..styled(style)
                });
                click(&mut reverb)
            });
            for (style, first) in Style::ALL.into_iter().zip(first).rev() {
                let mut fresh = Reverb::new(96_000.0);
                for reverb in [&mut reverb, &mut fresh] {
                    reverb.set(&Room {
                        shape,
                        ..styled(style)
                    });
                    assert!(click(reverb) == first, "{style:?} {shape:?}");
                }
            }
        }
    }

    #[test]
    fn walls_fill_the_time_before_the_room_and_leave_the_rest_alone() {
        let ring = |shape| {
            let room = Room {
                shape,
                wander: 0.0,
                ..Room::default()
            };
            rung(RATE, &room, 1.5)
        };
        let (bare, walled) = (ring(None), ring(Some(Shape::Box)));
        let (before, after) = (
            power_db(&walled, 0.0, 0.04) - power_db(&bare, 0.0, 0.04),
            power_db(&walled, 0.4, 1.4) - power_db(&bare, 0.4, 1.4),
        );
        println!("first 40 ms {before:+.1} dB, after 0.4 s {after:+.3} dB");
        assert!(before > 6.0 && after.abs() < 0.05);
    }

    #[test]
    fn frozen_in_every_style_the_room_holds() {
        for style in Style::ALL {
            let mut reverb = Reverb::new(RATE);
            let room = styled(style);
            reverb.set(&room);
            let mut noise = Scatter(7);
            let mut ring = |reverb: &mut Reverb, secs: f32, loud: f32| {
                let many = (secs * RATE) as usize;
                let power: f64 = (0..many)
                    .map(|_| {
                        let x = (noise.next() - 0.5) * loud;
                        (reverb.next(x, x).0 as f64).powi(2)
                    })
                    .sum();
                10.0 * (power / many as f64).log10()
            };
            ring(&mut reverb, 1.0, 0.5);
            reverb.set(&Room {
                frozen: true,
                ..room
            });
            ring(&mut reverb, 0.5, 0.5);
            let first = ring(&mut reverb, 2.0, 0.5);
            ring(&mut reverb, 20.0, 0.5);
            let last = ring(&mut reverb, 2.0, 0.5);
            println!("{style:?}: {first:.2} dB, {last:.2} later");
            assert!((first - last).abs() < 0.5, "{style:?}: {first} to {last}");
        }
    }

    #[test]
    fn a_room_of_another_size_gets_there_and_is_then_as_one_that_began_so() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            let mut reverb = Reverb::whole(rate);
            for size in [2.0, 0.25, 1.003, 1.9] {
                reverb.set(&Room {
                    size,
                    ..Room::default()
                });
                (0..(0.8 * rate) as usize).for_each(|_| {
                    reverb.next(0.0, 0.0);
                });
                let steps = reverb.steps.iter().chain([&reverb.scatter]);
                let banks = steps.map(|step| &step.lines).chain([&reverb.lines]);
                for (k, bank) in banks.enumerate() {
                    assert!(
                        !bank.moving,
                        "{rate} size {size}: bank {k} is still on its way"
                    );
                    assert_eq!(bank.len, bank.want);
                }
            }
        }
    }

    #[test]
    fn a_decay_dragged_from_end_to_end_bends_no_pitch_and_swells_nothing() {
        // A held tone in a room whose decay goes from half a second to ten
        // and back, a little every block. What is further from its pitch
        // than 60 Hz is a click, or the tone bent: a step that glided to
        // its new length would bend it by a fifth of its pitch.
        // Slowly, and then so fast that it is asked for the next length
        // before it is at the last, when it is fading all the time.
        for (size, wander, secs_a_way, most_bent) in [
            (0.25, 0.0, 2.5, -28.0),
            (0.5, 0.5, 2.5, -28.0),
            (1.0, 0.5, 2.5, -28.0),
            (0.5, 0.5, 0.25, -22.0),
        ] {
            let room = |secs: f32| Room {
                size,
                wander,
                decay: [secs; BANDS].into(),
                ..Room::default()
            };
            // Three tones, each by itself, since any one of them may stand
            // where the room has next to nothing.
            let heard = |moves: bool| {
                let (mut held, mut all, mut most, mut lengths) = (0.0f64, 0.0f64, 0.0f32, 0);
                for hz in [750.0, 1000.0, 1250.0] {
                    let mut reverb = Reverb::new(RATE);
                    reverb.set(&room(0.5));
                    let (mut c, mut s) = (0.0f64, 0.0f64);
                    let turn = 2.0 * PI * hz / RATE as f64;
                    for i in 0..5 * 48_000 {
                        if i % 64 == 0 && moves {
                            let along = (i as f32 / (secs_a_way * RATE)) % 2.0;
                            let up = 1.0 - (1.0 - along).abs();
                            let was = reverb.longer;
                            reverb.set(&room(0.5 * 20f32.powf(up)));
                            lengths += (reverb.longer != was) as usize;
                        }
                        let along = (i as f64 / 9_600.0).min(1.0);
                        let (sin, cos) = (turn * i as f64).sin_cos();
                        let x = (0.1 * along * sin) as f32;
                        let y = reverb.next(x, x).0;
                        most = most.max(y.abs());
                        if i < 24_000 {
                            continue;
                        }
                        let y = y as f64;
                        (c, s, all) = (c + y * cos, s + y * sin, all + y * y);
                        if (i + 1) % 384 == 0 {
                            held += 2.0 * (c * c + s * s) / 384.0;
                            (c, s) = (0.0, 0.0);
                        }
                    }
                }
                (
                    10.0 * ((all - held).max(1e-12) / all).log10(),
                    most,
                    lengths,
                )
            };
            let (still, loud, _) = heard(false);
            let (bent, most, lengths) = heard(true);
            println!(
                "size {size}: {bent:.1} dB off its pitch ({still:.1} still), \
                 {most:.2} at most ({loud:.2}), {lengths} lengths"
            );
            assert!(lengths >= 9, "size {size}: {lengths}");
            assert!(bent < most_bent, "size {size}: {bent} dB, {still} still");
            assert!(most < 1.0, "size {size}: {most}");
        }
    }

    // How a room moves from one setting to another and back under a held
    // tone: how far what is off its pitch is under it, in dB, and the
    // loudest it gets.
    fn off_its_pitch(hz: f64, room: impl Fn(f32) -> Room, secs_a_way: f32) -> (f64, f32) {
        let mut reverb = Reverb::new(RATE).with_swell();
        reverb.set(&room(0.0));
        let (mut c, mut s) = (0.0f64, 0.0f64);
        let (mut held, mut all, mut most) = (0.0f64, 0.0f64, 0.0f32);
        let turn = 2.0 * PI * hz / RATE as f64;
        for i in 0..5 * 48_000 {
            if i % 64 == 0 {
                let along = (i as f32 / (secs_a_way * RATE)) % 2.0;
                reverb.set(&room(1.0 - (1.0 - along).abs()));
            }
            let along = (i as f64 / 9_600.0).min(1.0);
            let (sin, cos) = (turn * i as f64).sin_cos();
            let x = (0.1 * along * sin) as f32;
            let y = reverb.next(x, x).0;
            most = most.max(y.abs());
            if i < 24_000 {
                continue;
            }
            let y = y as f64;
            (c, s, all) = (c + y * cos, s + y * sin, all + y * y);
            if (i + 1) % 384 == 0 {
                held += 2.0 * (c * c + s * s) / 384.0;
                (c, s) = (0.0, 0.0);
            }
        }
        (10.0 * ((all - held).max(1e-12) / all).log10(), most)
    }

    #[test]
    fn a_sparse_room_has_echoes_to_be_told_apart_and_is_as_loud_and_as_long() {
        let at = |secs: f32| (secs * RATE) as usize;
        for size in [0.25, 0.5, 1.0, 2.0] {
            let of = |sparse: f32| {
                let room = Room {
                    size,
                    sparse,
                    decay: [2.0; BANDS].into(),
                    ..Room::default()
                };
                let (left, right) = rung(RATE, &room, 3.0);
                let power = |x: &[f32]| x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
                // From where the room has begun.
                let begun = (left.iter().position(|x| x.abs() > 1e-3)).unwrap();
                let early = density(&left[begun + at(0.02)..begun + at(0.12)]);
                let late = density(&left[at(1.0)..at(1.1)]);
                let risen: Vec<f32> = (left[at(0.2)..at(1.4)].iter().enumerate())
                    .map(|(i, x)| x * 10f32.powf(3.0 * i as f32 / (RATE * 2.0)))
                    .collect();
                let secs = t60(&band(&left, RATE, 1000.0), RATE);
                let loud = 10.0 * (power(&left) + power(&right)).log10();
                (early, late, loud, secs, unevenness(&risen, RATE))
            };
            let all = [0.0, 0.5, 1.0].map(of);
            println!("size {size}: {all:.2?}");
            let [dense, half, sparse] = all;
            assert!(dense.0 > 0.85, "size {size}: {} dense", dense.0);
            assert!(
                half.0 < dense.0 - 0.1 && half.0 > sparse.0 + 0.1,
                "size {size}"
            );
            assert!((0.15..0.5).contains(&sparse.0), "size {size}: {}", sparse.0);
            for (_, late, loud, secs, uneven) in [half, sparse] {
                // Once it has been round a few times it is smooth.
                assert!(late > 0.85, "size {size}: {late} late");
                assert!((loud - dense.2).abs() < 0.5, "size {size}: {loud} dB");
                assert!((secs / 2.0 - 1.0).abs() < 0.08, "size {size}: {secs} s");
                assert!(uneven < dense.4 + 0.25, "size {size}: {uneven} uneven");
            }
        }
    }

    #[test]
    fn sparse_in_every_style_it_still_falls_in_the_times_asked() {
        let asked = [2.4, 2.2, 2.0, 1.5, 0.8];
        for style in Style::ALL {
            let room = Room {
                decay: asked.into(),
                sparse: 1.0,
                ..styled(style)
            };
            let (left, _) = rung(RATE, &room, 3.5);
            for (hz, want) in DECAY_AT.into_iter().zip(asked) {
                if hz > 8000.0 && style != Style::Clean && style != Style::Plate {
                    continue;
                }
                let took = t60(&band(&left, RATE, hz), RATE);
                println!("{style:?} at {hz}: {took:.3} of {want}");
                assert!(
                    (took / want - 1.0).abs() < 0.12,
                    "{style:?} at {hz}: {took}"
                );
            }
        }
    }

    #[test]
    fn a_room_made_sparse_and_dense_as_a_note_is_held_does_not_click() {
        for size in [0.5, 1.0] {
            let room = |up: f32, moves: f32| Room {
                size,
                sparse: up * moves,
                decay: [2.0; BANDS].into(),
                ..Room::default()
            };
            for hz in [750.0, 1000.0] {
                let (still, loud) = off_its_pitch(hz, |up| room(up, 0.0), 0.5);
                let (slow, most) = off_its_pitch(hz, |up| room(up, 1.0), 2.5);
                // And thrown from one end to the other.
                let (thrown, top) = off_its_pitch(hz, |up| room(up.round(), 1.0), 0.5);
                println!("size {size}, {hz}: {still:.1} still, {slow:.1}, {thrown:.1} thrown");
                assert!(slow < -28.0, "size {size}, {hz}: {slow}, {still} still");
                assert!(thrown < -22.0, "size {size}, {hz}: {thrown}, {still} still");
                assert!(most.max(top) < 2.5 * loud, "{most}, {top} against {loud}");
            }
        }
    }

    #[test]
    fn a_frozen_room_holds_as_it_is_asked_to_be_sparser() {
        let room = |frozen: bool, sparse: f32| Room {
            frozen,
            sparse,
            wander: 0.0,
            ..Room::default()
        };
        for from in [0.0, 1.0] {
            let mut reverb = Reverb::new(RATE);
            reverb.set(&room(false, from));
            let mut noise = Scatter(7);
            (0..48_000).for_each(|_| {
                let x = noise.next() - 0.5;
                reverb.next(x, x);
            });
            reverb.set(&room(true, from));
            let mut loud = |to: f32| {
                reverb.set(&room(true, to));
                let sum = (0..96_000).map(|_| (reverb.next(0.0, 0.0).0 as f64).powi(2));
                10.0 * sum.sum::<f64>().log10()
            };
            let before = loud(from);
            (0..8).for_each(|k| {
                loud((k % 2) as f32);
            });
            let after = loud(from);
            println!("from {from}: {before:.2} dB, {after:.2} after");
            assert!(
                (before - after).abs() < 0.3,
                "from {from}: {before} to {after}"
            );
        }
    }

    #[test]
    fn able_to_swell_and_not_asked_to_a_room_is_what_it_was() {
        for style in Style::ALL {
            let mut plain = Reverb::new(RATE);
            let mut able = Reverb::new(RATE).with_swell();
            for i in 0..20_000 {
                if i % 64 == 0 {
                    plain.set(&styled(style));
                    able.set(&styled(style));
                }
                let x = (i as f32 * 0.05).sin() * if i < 9000 { 0.5 } else { 0.0 };
                assert_eq!(plain.next(x, -x), able.next(x, -x), "{i}, {style:?}");
            }
        }
    }

    // A room's level every hundredth of a second, each over a twentieth,
    // in dB under its loudest.
    fn levels(left: &[f32], right: &[f32]) -> Vec<f64> {
        let hop = (RATE * 0.01) as usize;
        let power: Vec<f64> = (left.chunks(hop).zip(right.chunks(hop)))
            .map(|(l, r)| l.iter().chain(r).map(|x| (*x as f64).powi(2)).sum())
            .collect();
        let over: Vec<f64> = power.windows(5).map(|five| five.iter().sum()).collect();
        let most = over.iter().copied().fold(0.0, f64::max);
        over.iter().map(|x| 10.0 * (x / most).log10()).collect()
    }

    #[test]
    fn a_room_that_swells_comes_up_holds_and_then_falls_as_it_was_asked_to() {
        for (size, secs) in [(0.5, 0.5), (1.0, 1.0), (1.0, 2.4), (2.0, 2.4)] {
            let of = |swell: f32| {
                let room = Room {
                    size,
                    swell,
                    decay: [secs; BANDS].into(),
                    ..Room::default()
                };
                let able = Reverb::new(RATE).with_swell();
                let (left, right) = rung_in(able, RATE, &room, 1.0 + 2.0 * secs);
                let levels = levels(&left, &right);
                // When it is first within 3 dB of its loudest, and last.
                let near = |x: &&f64| **x > -3.0;
                let first = levels.iter().position(|x| near(&x)).unwrap() as f32 * 0.01;
                let last = levels.iter().rposition(|x| near(&x)).unwrap() as f32 * 0.01;
                let power = |x: &[f32]| x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
                let from = ((swell + 0.2 * size) * RATE) as usize;
                let falls = t60(&band(&left[from..], RATE, 1000.0), RATE);
                let loud = 10.0 * (power(&left) + power(&right)).log10();
                (first, last, falls, loud)
            };
            let none = of(0.0);
            for swell in [0.1, 0.25, 0.5] {
                let has = of(swell);
                println!("size {size}, {secs} s, {swell}: {none:.2?} to {has:.2?}");
                let what = format!("size {size}, {secs} s, {swell}");
                let (later, longer) = (has.0 - none.0, has.1 - none.1);
                assert!(later > 0.15 * swell, "{what}: {later} later");
                let off = (longer - swell).abs();
                assert!(off < 0.03 + 0.35 * swell, "{what}: {longer} longer");
                assert!((has.2 / secs - 1.0).abs() < 0.08, "{what}: {} s", has.2);
                assert!((has.3 - none.3).abs() < 0.5, "{what}: {} dB", has.3);
            }
        }
    }

    #[test]
    fn a_room_that_swells_is_nearly_as_even_and_as_dense_as_one_that_does_not() {
        for size in [0.25, 0.5, 1.0, 2.0] {
            let of = |swell: f32| {
                let room = Room {
                    size,
                    swell,
                    decay: [2.0; BANDS].into(),
                    ..Room::default()
                };
                let able = Reverb::new(RATE).with_swell();
                let (left, _) = rung_in(able, RATE, &room, 1.5 + swell);
                let at = |secs: f32| (secs * RATE) as usize;
                let from = at(0.2 + swell);
                let risen: Vec<f32> = (left[from..from + at(1.2)].iter().enumerate())
                    .map(|(i, x)| x * 10f32.powf(3.0 * i as f32 / (RATE * 2.0)))
                    .collect();
                // In short stretches, since it is getting louder, and from
                // where a room so large has begun to come up.
                let begun = at(0.08 + 0.06 * size + 0.1 * swell);
                let coming = left[begun..begun + at(0.1)].chunks(at(0.02));
                let coming = coming.map(density);
                (unevenness(&risen, RATE), coming.sum::<f32>() / 5.0)
            };
            let none = of(0.0);
            let swells = [0.01, 0.05, 0.12, 0.25, 0.5];
            let all = swells.map(of);
            println!("size {size}: {none:.2?} to {all:.2?}");
            let uneven = all.iter().map(|has| has.0).sum::<f64>() / all.len() as f64;
            assert!(uneven < none.0 + 0.45, "size {size}: {uneven}");
            for (swell, has) in swells.into_iter().zip(all) {
                assert!(has.0 < none.0 + 0.7, "size {size}, {swell}: {}", has.0);
                assert!(has.1 > 0.85, "size {size}, {swell}: {} dense", has.1);
            }
        }
    }

    #[test]
    fn swelling_in_every_style_it_still_falls_in_the_times_asked() {
        let asked = [2.4, 2.2, 2.0, 1.5, 0.8];
        for style in Style::ALL {
            let room = Room {
                decay: asked.into(),
                swell: 0.3,
                ..styled(style)
            };
            let able = Reverb::new(RATE).with_swell();
            let (left, _) = rung_in(able, RATE, &room, 4.0);
            for (hz, want) in DECAY_AT.into_iter().zip(asked) {
                if hz > 8000.0 && style != Style::Clean && style != Style::Plate {
                    continue;
                }
                let took = t60(&band(&left, RATE, hz), RATE);
                println!("{style:?} at {hz}: {took:.3} of {want}");
                let off = (took / want - 1.0).abs();
                assert!(off < 0.12, "{style:?} at {hz}: {took}");
            }
        }
    }

    #[test]
    fn a_swell_moved_as_a_note_is_held_does_not_click() {
        for size in [0.5, 1.0] {
            let room = |up: f32, moves: f32| Room {
                size,
                swell: 0.5 * up * moves,
                decay: [2.0; BANDS].into(),
                ..Room::default()
            };
            for hz in [750.0, 1000.0] {
                let (still, loud) = off_its_pitch(hz, |up| room(up, 0.0), 0.5);
                let (slow, most) = off_its_pitch(hz, |up| room(up, 1.0), 2.5);
                let (thrown, top) = off_its_pitch(hz, |up| room(up.round(), 1.0), 0.5);
                println!("size {size}, {hz}: {still:.1} still, {slow:.1}, {thrown:.1} thrown");
                assert!(slow < -27.0, "size {size}, {hz}: {slow}, {still} still");
                assert!(thrown < -22.0, "size {size}, {hz}: {thrown}, {still} still");
                assert!(most.max(top) < 2.5 * loud, "{most}, {top} against {loud}");
            }
        }
    }

    #[test]
    fn frozen_a_room_that_swells_holds_and_lets_in_no_more() {
        let room = |frozen: bool| Room {
            frozen,
            swell: 0.5,
            wander: 0.0,
            ..Room::default()
        };
        let mut reverb = Reverb::new(RATE).with_swell();
        reverb.set(&room(false));
        let mut noise = Scatter(7);
        for _ in 0..72_000 {
            let x = noise.next() - 0.5;
            reverb.next(x, x);
        }
        reverb.set(&room(true));
        let mut loud = |secs: f32| {
            let sum = (0..(secs * RATE) as usize).map(|_| (reverb.next(0.0, 0.0).0 as f64).powi(2));
            10.0 * (sum.sum::<f64>() / secs as f64).log10()
        };
        // What is still in the diffuser goes in, as it does with no swell.
        loud(0.3);
        let (before, after) = (loud(2.0), loud(10.0));
        println!("{before:.2} dB, {after:.2} after");
        assert!((before - after).abs() < 0.3, "{before} to {after}");
    }

    #[test]
    fn a_frozen_room_holds_while_its_decay_is_dragged() {
        let room = |frozen: bool, up: f32| Room {
            size: 0.25 * 8f32.powf(1.0 - up),
            decay: [0.5 * 20f32.powf(up); BANDS].into(),
            wander: 0.0,
            frozen,
            ..Room::default()
        };
        let mut scatter = Scatter(5);
        let mut reverb = Reverb::new(RATE);
        reverb.set(&room(false, 1.0));
        for _ in 0..48_000 {
            let x = scatter.next() - 0.5;
            reverb.next(x, x);
        }
        let level = |reverb: &mut Reverb, drag: bool| {
            let mut sum = 0.0f64;
            for i in 0..4 * 48_000 {
                if drag && i % 64 == 0 {
                    let along = (i as f32 / 24_000.0) % 2.0;
                    let up = (1.0 - along).abs();
                    let size = room(true, 1.0).size;
                    reverb.set(&Room {
                        size,
                        ..room(true, up)
                    });
                }
                let (l, r) = reverb.next(0.0, 0.0);
                sum += (l * l + r * r) as f64;
            }
            10.0 * sum.log10()
        };
        reverb.set(&room(true, 1.0));
        let held = level(&mut reverb, false);
        level(&mut reverb, true);
        let after = level(&mut reverb, false) - held;
        println!("{after:.2} dB after its decay was dragged");
        assert!(after.abs() < 0.3, "{after} dB");
        // From the smallest with its step at its longest, to the largest:
        // nothing may be asked for that there is no room for.
        reverb.set(&room(true, 0.0));
        assert!(level(&mut reverb, false).is_finite());
    }

    #[test]
    fn every_delay_has_room_for_the_longest_it_is_asked_for() {
        // Read further back than it holds, a bank gives what was written
        // since and not what was asked, and says nothing.
        for (rate, style) in [
            22_050.0f32,
            32_000.0,
            44_100.0,
            48_000.0,
            64_000.0,
            192_000.0,
        ]
        .into_iter()
        .flat_map(|rate| Style::ALL.map(|style| (rate, style)))
        {
            let mut reverb = Reverb::new(rate);
            for size in [SIZE.0, 1.0, 1.5, SIZE.1] {
                reverb.set(&Room {
                    size,
                    style,
                    decay: [30.0; BANDS].into(),
                    ..Room::default()
                });
                reverb.reset();
                let steps = reverb.steps.iter().chain([&reverb.scatter]);
                let banks = steps.map(|step| &step.lines).chain([&reverb.lines]);
                for (k, bank) in banks.enumerate() {
                    let longest = bank.want.iter().fold(0.0f32, |a, b| a.max(*b));
                    assert!(
                        (longest as usize) < bank.mask,
                        "{rate}, {style:?}, size {size}: bank {k} holds {} of {longest}",
                        bank.mask
                    );
                }
            }
        }
    }

    #[test]
    fn the_lines_abreast_lose_what_each_does_by_itself_to_the_bit() {
        let shelf = |hz, secs| Point {
            stands: Stands::Shelf,
            ..Point::at(hz, secs)
        };
        let decays = [
            Decay::at(&[(1000.0, 2.0)]),
            Decay::default(),
            Decay::of(&[
                Point::at(80.0, 3.0),
                shelf(300.0, 1.0),
                shelf(2_000.0, 2.5),
                Point::at(9_000.0, 0.6),
            ]),
        ];
        // As any processor does it, and as one does that takes four at once.
        let ways = [false, wide()].map(|wide| decays.map(|decay| (wide, decay)));
        for (wide, decay) in ways.into_iter().flatten() {
            let mut reverb = Reverb::new(48_000.0);
            reverb.set(&Room {
                decay,
                ..Room::default()
            });
            reverb.reset();
            let mut alone = *reverb.losses;
            let mut lines = *reverb.losses;
            let mut abreast = Abreast::new();
            abreast.wide = wide;
            let mut chance = Scatter(7);
            for i in 0..4_000 {
                let mut x: [f32; N] = std::array::from_fn(|_| chance.next() - 0.5);
                // What is no sound, in one line and then another.
                if i % 1_000 == 999 {
                    x[i / 1_000] = f32::NAN;
                }
                let want: [f32; N] = std::array::from_fn(|k| alone[k].next(x[k]));
                // Given back and taken again on the way, as by a move.
                if i % 700 == 0 {
                    abreast.give_back(&mut lines);
                    abreast.take(&lines);
                }
                abreast.next(&mut x);
                assert_eq!(x.map(f32::to_bits), want.map(f32::to_bits), "{wide}, {i}");
            }
            abreast.give_back(&mut lines);
            assert_eq!(lines, alone);
        }
    }

    #[test]
    fn a_moved_level_of_the_walls_or_the_echoes_gets_to_where_it_was_sent() {
        for rate in [44_100.0f32, 48_000.0, 192_000.0] {
            let mut reverb = Reverb::new(rate);
            for (walls, distance) in [(4.0, 0.3), (1.0, 0.0), (0.063, 0.77), (3.1, 1.0)] {
                reverb.set(&Room {
                    walls,
                    distance,
                    shape: Some(Shape::Box),
                    ..Room::default()
                });
                (0..rate as usize).for_each(|_| {
                    reverb.next(0.0, 0.0);
                });
                assert_eq!(reverb.walls, walls, "{rate}: walls");
                assert_eq!(reverb.near, reverb.near_want, "{rate}: echoes");
            }
        }
    }

    // A recording's first echoes: some on each side in the first tenth
    // of a second, and the tone of what follows.
    fn first_echoes(tone: [f32; TONES]) -> FirstEchoes {
        let mut chance = Scatter(77);
        let mut side = |_: usize| {
            let mut side = vec![0.0f32; 4800];
            for k in 0..40 {
                let at = 300 + k * 110 + (chance.next() * 60.0) as usize;
                let gain = 0.2 * (-(k as f32) / 15.0).exp() * (chance.next() - 0.5);
                // Each a few samples wide, as a wall gives one back.
                for (i, share) in [0.25, 0.5, 0.25].into_iter().enumerate() {
                    side[at + i] += gain * share;
                }
            }
            side
        };
        let sides = [side(0), side(1)];
        FirstEchoes::new(sides, tone).unwrap()
    }

    #[test]
    fn able_to_have_a_recordings_echoes_and_with_none_it_is_what_it_was() {
        for shape in [None, Some(Shape::Long)] {
            let room = Room {
                shape,
                distance: 0.6,
                ..Room::default()
            };
            for rate in [RATE, 96_000.0] {
                let mut plain = Reverb::new(rate);
                let mut able = Reverb::new(rate).with_echoes();
                for i in 0..20_000 {
                    if i % 64 == 0 {
                        plain.set(&room);
                        able.set(&room);
                        able.set_echoes(None);
                    }
                    let x = (i as f32 * 0.05).sin() * if i < 9000 { 0.5 } else { 0.0 };
                    assert_eq!(plain.next(x, -x), able.next(x, -x), "{i}, {shape:?}");
                }
            }
        }
    }

    #[test]
    fn a_recordings_first_echoes_come_back_as_they_were_and_then_the_room() {
        let want = first_echoes([0.0; TONES]);
        for (rate, late) in [(RATE, 0.0), (RATE, 30.0), (96_000.0, 0.0)] {
            // The room after them is our own: what is left when it is
            // taken away is the echoes.
            let run = |walls: f32| {
                let mut reverb = Reverb::new(rate).with_echoes();
                reverb.set_predelay(late);
                reverb.set(&Room {
                    walls,
                    // Walls of its own are not heard beside them.
                    shape: Some(Shape::Fan),
                    ..Room::default()
                });
                reverb.set_echoes(Some(&want));
                reverb.reset();
                (0..(0.4 * rate) as usize)
                    .map(|i| {
                        let click = if i == 0 { 1.0 } else { 0.0 };
                        reverb.next(click, click).0
                    })
                    .collect::<Vec<f32>>()
            };
            let (with, without) = (run(1.0), run(0.0));
            let half = run(0.5);
            assert!(without.iter().fold(0.0f32, |a, x| a.max(x.abs())) > 0.001);
            let echoes: Vec<f32> = with.iter().zip(&without).map(|(a, b)| a - b).collect();
            for ((all, half), none) in with.iter().zip(&half).zip(&without) {
                assert!((0.5 * (all + none) - half).abs() < 1e-6);
            }
            if rate == RATE {
                let from = (late * 0.001 * rate) as usize;
                for (i, got) in echoes.iter().enumerate() {
                    let at = i.checked_sub(from).and_then(|i| want.sides()[0].get(i));
                    let at = at.copied().unwrap_or(0.0);
                    assert!((got - at).abs() < 1e-6, "{late}, {i}: {got} for {at}");
                }
            } else {
                // Half the rate and back: as much sound, a hair later.
                let power = |x: &[f32]| x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
                let off = power(&echoes) / rate as f64 / (power(want.sides()[0]) / RATE as f64);
                assert!((off * 4.0 - 1.0).abs() < 0.1, "{off}");
            }
        }
    }

    #[test]
    fn what_follows_them_has_the_tone_it_was_given() {
        let tones = [
            [0.0; TONES],
            [-12.0, -6.0, 0.0, 0.0, 0.0, -3.0, -6.0, -12.0, -20.0],
            [6.0, 3.0, 0.0, -6.0, 0.0, 4.0, 0.0, 0.0, -10.0],
        ];
        let loud = |tone: [f32; TONES]| {
            let silent = FirstEchoes::new([vec![0.0; 9], vec![0.0; 9]], tone).unwrap();
            let mut reverb = Reverb::new(RATE).with_echoes();
            reverb.set_echoes(Some(&silent));
            let (left, _) = rung_in(reverb, RATE, &Room::default(), 1.5);
            [1, 2, 3, 4, 5, 6, 7].map(|k| {
                let power: f64 = band(&left, RATE, tone_hz(k)).iter().sum();
                10.0 * power.log10() as f32
            })
        };
        let flat = loud(tones[0]);
        for tone in tones {
            for (k, (got, flat)) in loud(tone).into_iter().zip(flat).enumerate() {
                let want = tone[k + 1];
                // A band an octave wide hears its neighbours too.
                assert!(
                    (got - flat - want).abs() < 2.0,
                    "{tone:?}, {k}: {}",
                    got - flat
                );
            }
        }
    }

    #[test]
    fn a_recording_put_in_and_taken_out_as_it_plays_makes_no_click() {
        let (one, other) = (first_echoes([0.0; TONES]), first_echoes([-9.0; TONES]));
        // How far the sound bends from one sample to the next, which a
        // click does a good deal more than a low tone in a room.
        let most = |asks: &[Option<&FirstEchoes>]| {
            let mut reverb = Reverb::new(RATE).with_echoes();
            reverb.set(&Room::default());
            let (mut before, mut last, mut most) = (0.0f32, 0.0f32, 0.0f32);
            for block in 0..2400 {
                reverb.set_echoes(asks[(block / 200) % asks.len()]);
                for i in 0..64 {
                    let x = 0.5 * ((block * 64 + i) as f32 * 0.02).sin();
                    let (y, _) = reverb.next(x, x);
                    assert!(y.is_finite());
                    if block > 20 {
                        most = most.max((y - 2.0 * last + before).abs());
                    }
                    (before, last) = (last, y);
                }
            }
            most
        };
        let still = most(&[Some(&one)]).max(most(&[None]));
        let moved = most(&[None, Some(&one), Some(&other), None, Some(&other)]);
        assert!(moved < 3.0 * still, "{moved} where unmoved it is {still}");
    }

    #[test]
    fn frozen_with_a_recordings_echoes_it_holds_as_ever() {
        let want = first_echoes([-3.0; TONES]);
        let mut chance = Scatter(8);
        let mut reverb = Reverb::new(RATE).with_echoes();
        let mut level = |frozen: bool, blocks: usize| {
            let room = Room {
                frozen,
                ..Room::default()
            };
            let mut sum = 0.0f64;
            for _ in 0..blocks {
                reverb.set(&room);
                reverb.set_echoes(Some(&want));
                for _ in 0..64 {
                    let (l, r) = reverb.next(chance.next() - 0.5, chance.next() - 0.5);
                    sum += (l * l + r * r) as f64;
                }
            }
            10.0 * (sum / blocks as f64).log10()
        };
        level(false, 1500);
        // The echoes of what was let in ring out, and the room stays.
        level(true, 750);
        let held = level(true, 750);
        level(true, 5000);
        let after = level(true, 750);
        assert!((held - after).abs() < 0.3, "{held} then {after}");
    }

    #[test]
    #[ignore = "says what they cost"]
    fn what_a_recordings_echoes_cost() {
        let long = || {
            let mut chance = Scatter(5);
            let side = |_: usize| (0..9600).map(|_| 0.01 * chance.next()).collect();
            let sides = [0, 1].map(side);
            FirstEchoes::new(sides, [-3.0; TONES]).unwrap()
        };
        for (rate, whole) in [
            (48_000.0, false),
            (96_000.0, false),
            (96_000.0, true),
            (192_000.0, true),
        ] {
            let want = long();
            let mut costs = [0.0f64; 2];
            let mut all = [Vec::new(), Vec::new()];
            for (which, cost) in costs.iter_mut().enumerate() {
                let new = if whole { Reverb::whole } else { Reverb::new };
                let mut reverb = new(rate).with_echoes();
                reverb.set(&Room::default());
                let echoes = (which == 1).then_some(&want);
                let at = std::time::Instant::now();
                reverb.set_echoes(echoes);
                if which == 1 {
                    println!("{rate} {whole}: there at once in {:?}", at.elapsed());
                }
                let blocks = (4.0 * rate) as usize / 64;
                for block in 0..blocks {
                    let at = std::time::Instant::now();
                    reverb.set_echoes(echoes);
                    for i in 0..64 {
                        let x = (i as f32 * 0.1).sin() * 0.3;
                        std::hint::black_box(reverb.next(x, -x));
                    }
                    let took = at.elapsed().as_secs_f64();
                    *cost += took;
                    if block > 50 {
                        all[which].push(took);
                    }
                }
            }
            let of = |secs: f64| 100.0 * secs / 4.0;
            let block = 100.0 * rate as f64 / 64.0;
            // Of a thousand blocks: the very worst is the machine's.
            let worst = all.map(|mut all| {
                all.sort_by(f64::total_cmp);
                all[all.len() * 998 / 1000]
            });
            println!(
                "{rate} {whole}: {:.2}% of a core without, {:.2}% with; worst block of 64 {:.0}% and {:.0}% of its length",
                of(costs[0]),
                of(costs[1]),
                worst[0] * block,
                worst[1] * block
            );
        }
    }
}
