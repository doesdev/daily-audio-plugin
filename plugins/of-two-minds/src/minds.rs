//! The two crowds: one on the left and one on the right, the same
//! number of voices in each. Each voice claps once a beat, somewhere
//! in it, and once a beat it moves towards the others by how far out
//! of step it is: pulled by its own crowd and, less, by the other, and
//! hearing them all a little late (Lag). That is the rule of Abrams,
//! Mirollo, Strogatz and Wiley (2008) for two groups of the same
//! oscillators, taken a beat at a time, and pulled so, two crowds that
//! are alike in every way need not end alike: one can come into step
//! while the other never does. Nothing here knows about sound: it
//! says where in the beat each voice claps, and `lib.rs` plays them.

use std::f64::consts::{PI, TAU};

/// The most voices a crowd can have.
pub const MOST_A_SIDE: usize = 6;
/// The left crowd and the right.
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;

/// What the crowds are asked to do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rule {
    /// How many voices each crowd has.
    pub voices: usize,
    /// How far each moves a beat, 0 to 1: at 1, as far as the pull
    /// says in one step.
    pub pull: f64,
    /// How hard the other crowd is heard against one's own, 0 to 1.
    pub across: f64,
    /// How late the others are heard, in degrees of a beat's turn.
    pub lag_deg: f64,
}

/// Where both crowds have got to.
#[derive(Clone, Copy, Debug)]
pub struct Minds {
    voices: usize,
    /// Where in its turn each voice claps, in radians about the beat.
    at: [[f64; MOST_A_SIDE]; 2],
}

// Numbers that look scattered but never bunch, the same every time:
// multiples of `by` with the whole part dropped, 0 to 1.
fn spread(voice: usize, by: f64) -> f64 {
    ((voice + 1) as f64 * by).fract()
}

/// Where a phase stands as a share of a turn, -0.5 to 0.5, with the
/// beat at nought.
pub fn place(phase: f64) -> f64 {
    (phase / TAU + 0.5).rem_euclid(1.0) - 0.5
}

// How the two crowds begin: the left bunched within a third of a turn
// about the beat, the right spread evenly all round it with a little
// unevenness of its own, so that the two are told apart by where they
// stand and by nothing else.
const LEFT_STARTS: f64 = 0.618_033_988_7;
const RIGHT_STARTS: f64 = 0.754_877_666_2;
const LEFT_BUNCH: f64 = 0.3;
const RIGHT_UNEVEN: f64 = 0.15;
// How many times over a crowd's agreement weighs where the whole is
// centred: out of step at 0.6, a crowd counts for under a fiftieth.
const WEIGHT: i32 = 8;

impl Minds {
    /// Both crowds as they begin, with `voices` in each.
    pub fn new(voices: usize) -> Self {
        let voices = voices.clamp(1, MOST_A_SIDE);
        let mut at = [[0.0; MOST_A_SIDE]; 2];
        for v in 0..voices {
            at[LEFT][v] = TAU * LEFT_BUNCH * (spread(v, LEFT_STARTS) - 0.5);
            at[RIGHT][v] =
                TAU * (v as f64 / voices as f64 + RIGHT_UNEVEN * (spread(v, RIGHT_STARTS) - 0.5));
        }
        let mut minds = Self { voices, at };
        minds.centre();
        minds
    }

    pub fn voices(&self) -> usize {
        self.voices
    }

    // Each crowd's middle, as a point in the circle the beat goes
    // round: its distance out is how far it agrees.
    fn middle(&self, side: usize) -> (f64, f64) {
        let n = self.voices as f64;
        self.at[side][..self.voices]
            .iter()
            .fold((0.0, 0.0), |(c, s), x| (c + x.cos() / n, s + x.sin() / n))
    }

    // Turns both crowds together so that where they agree is on the
    // beat: pulled late, a crowd in step goes round and round the beat,
    // and turning the whole does not change what each hears of the
    // rest. Each crowd's middle counts by how far it agrees, many times
    // over, so that one out of step, whose middle wanders, does not
    // shake the one in step off the beat.
    fn centre(&mut self) {
        let [(lc, ls), (rc, rs)] = [LEFT, RIGHT].map(|side| {
            let (c, s) = self.middle(side);
            let weight = c.hypot(s).powi(WEIGHT);
            (c * weight, s * weight)
        });
        let (c, s) = (lc + rc, ls + rs);
        if c.hypot(s) < 1e-6 {
            return;
        }
        let by = s.atan2(c);
        for x in self
            .at
            .iter_mut()
            .flat_map(|side| side[..self.voices].iter_mut())
        {
            *x = (*x - by + PI).rem_euclid(TAU) - PI;
        }
    }

    /// One beat on: each voice moves by the pull of its own crowd and,
    /// `across` as hard against its own, of the other's, each heard
    /// `lag_deg` late.
    pub fn step(&mut self, rule: &Rule) {
        let own = 1.0 / (1.0 + rule.across);
        let other = rule.across / (1.0 + rule.across);
        let lag = rule.lag_deg.to_radians();
        let (cl, sl) = self.middle(LEFT);
        let (cr, sr) = self.middle(RIGHT);
        let was = self.at;
        for side in [LEFT, RIGHT] {
            let (mc, ms) = if side == LEFT { (cl, sl) } else { (cr, sr) };
            let (oc, os) = if side == LEFT { (cr, sr) } else { (cl, sl) };
            // Of all of a crowd's sin(theirs - mine - lag), by way of its
            // middle: the same sum, taken once.
            let (c, s) = (own * mc + other * oc, own * ms + other * os);
            for (x, was) in self.at[side][..self.voices].iter_mut().zip(&was[side]) {
                let (sin, cos) = (was + lag).sin_cos();
                *x = was + rule.pull * (s * cos - c * sin);
            }
        }
        self.centre();
    }

    /// How far each crowd is in step, 0 (scattered evenly round the
    /// beat) to 1 (as one).
    pub fn agreed(&self) -> [f64; 2] {
        [LEFT, RIGHT].map(|side| {
            let (c, s) = self.middle(side);
            c.hypot(s)
        })
    }

    /// Where in the beat a voice claps, as a share of a turn, -0.5 to
    /// 0.5, the beat at nought.
    pub fn placed(&self, side: usize, voice: usize) -> f64 {
        place(self.at[side][voice])
    }
}
