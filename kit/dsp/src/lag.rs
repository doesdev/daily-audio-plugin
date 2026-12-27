//! Steel's lag, worked between the samples. A steel core's
//! magnetisation follows the flux only once the flux has moved far
//! enough either way, and stands still until it has.
//!
//! So each time the flux has turned there is a moment when the lag
//! lets go and is off at full speed at once. That is a corner in the
//! flux and a jump in the sound, and a jump holds every pitch there
//! is, falling so slowly that some of it folds back into hearing at
//! any rate: worked at the samples alone, 44 dB under a full level
//! tone at the plain rate and still only 95 at sixteen times it.
//!
//! In a coil the lag is in the current and the current is the sound, so
//! there it is the sound that turns a corner, and what follows is the
//! same.
//!
//! Here the flux is drawn as a curve through its samples, the lag is
//! moved along that, and the moment it lets go is found where it
//! falls. The corner is then rounded off over the two samples either
//! side of it, with the little of the top that rounding dulls put
//! back. What rounds the samples before it has to be guessed at from
//! how the flux has been going, by a guess that is exact for one tone
//! at any pitch. Guessed wrong, the lag is out by a small part of a
//! step for a sample or two and right again after. `docs/quality.md`
//! has what it is worth.

use crate::Reach;

// How much of what the guess is made from is kept from one sample to
// the next: it is made from the last few.
const KEPT: f64 = 0.8;

// How much a corner that was guessed at and never came is counted as,
// beside one that did. What was done for it is left as a bump a sample
// or two long, which at the plain rate folds 14 dB more than the jump
// itself would have, and at twice the rate is seldom there.
const WRONG: f64 = 5.0;

// The furthest what is found between the samples may be from what the
// samples alone say, where it is fed back, as a share of the flux's
// faster step of the last two. A tone five samples long asks for this
// much, and a wrong guess round a loop for far more.
const MOST: f64 = 0.2;

// A moment the lag lets go: how many samples ago, and its speed then,
// in flux a sample.
#[derive(Debug, Clone, Copy, Default)]
struct Corner {
    ago: f64,
    speed: f64,
}

impl Corner {
    // What rounds it off, `on` samples after it was last counted.
    #[inline]
    fn rounds(&self, on: f64) -> f64 {
        match self.speed == 0.0 {
            true => 0.0,
            false => self.speed * rounding((self.ago + on).abs()),
        }
    }
}

// How far a corner of slope one is lifted `away` samples from it. The
// first part is the corner smoothed by a triangle a sample either
// way. The rest takes off an eighth of how that bends, which puts
// back what the triangle, and the difference between samples that the
// core's sound is made of, take from the top of what is heard.
#[inline]
fn rounding(away: f64) -> f64 {
    if away >= 2.0 {
        return 0.0;
    }
    let far = 2.0 - away;
    if away >= 1.0 {
        return -far * far * far / 48.0;
    }
    let near = 1.0 - away;
    near * near * near / 6.0 - (2.0 / 3.0 - away * away * (1.0 - 0.5 * away)) / 8.0
}

// The flux from one sample to the next: where it goes from and to,
// and how fast it moves at each end.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    from: f64,
    to: f64,
    starts: f64,
    ends: f64,
}

// What the lag did over one stretch.
#[derive(Debug, Clone, Copy, Default)]
struct Went {
    at: f64,
    // Which way it is being dragged: up, down, or nought for not.
    way: f64,
    corners: [Corner; 2],
    // How suddenly it came to stand or was off, squared: the jumps in
    // how fast its speed changes.
    turned: f64,
}

impl Stretch {
    #[inline]
    fn drag(&self, at: f64, way: f64, play: f64) -> Went {
        let moved = self.to - self.from;
        let turns = self.starts * self.ends < 0.0;
        if !turns && moved * way > 0.0 {
            // Dragged on as it was.
            let at = self.to - way * play;
            return Went {
                at,
                way,
                ..Went::default()
            };
        }
        if !turns && (self.to - at).abs() <= play {
            return Went {
                at,
                ..Went::default()
            };
        }
        self.lets_go(at, way, play)
    }

    // The same where it turns or lets go on the way.
    #[inline(never)]
    fn lets_go(&self, at: f64, way: f64, play: f64) -> Went {
        let mut went = Went {
            at,
            way,
            ..Went::default()
        };
        let moved = self.to - self.from;
        // The one cubic with both ends and both speeds.
        let b = 3.0 * moved - 2.0 * self.starts - self.ends;
        let c = self.starts + self.ends - 2.0 * moved;
        let flux = |t: f64| self.from + t * (self.starts + t * (b + t * c));
        let speed = |t: f64| self.starts + t * (2.0 * b + t * 3.0 * c);
        let bow = |t: f64| 2.0 * b + 6.0 * c * t;

        let turn = match self.starts * self.ends < 0.0 {
            true => {
                let guess = self.starts / (self.starts - self.ends);
                let way = self.starts.signum();
                nought((0.0, 1.0), guess, |t| (-way * speed(t), -way * bow(t)))
            }
            false => 1.0,
        };
        let peak = flux(turn);
        let pieces = [(0.0, self.from, turn, peak), (turn, peak, 1.0, self.to)];
        for (n, (begins, low, ends, high)) in pieces.into_iter().enumerate() {
            if n == 1 {
                if turn >= 1.0 {
                    break;
                }
                if went.way != 0.0 {
                    went.turned += bow(turn).powi(2);
                }
            }
            let way = (high - low).signum();
            if high == low {
                continue;
            }
            if went.way != way {
                went.way = 0.0;
            }
            let edge = went.at + way * play;
            if (high - edge) * way <= 0.0 {
                continue;
            }
            if went.way == 0.0 {
                let guess =
                    begins + (ends - begins) * ((edge - low) / (high - low)).clamp(0.0, 1.0);
                let t = nought((begins, ends), guess, |t| {
                    ((flux(t) - edge) * way, speed(t) * way)
                });
                went.corners[n] = Corner {
                    ago: 1.0 - t,
                    speed: speed(t),
                };
                went.turned += bow(t).powi(2);
            }
            (went.at, went.way) = (high - way * play, way);
        }
        // Where the play itself has just been made smaller.
        went.at = went.at.clamp(self.to - play, self.to + play);
        went
    }
}

// Where `f`, which rises from under nought to over it between `low`
// and `high`, is nought. It gives its value and its slope.
#[inline]
fn nought((mut low, mut high): (f64, f64), guess: f64, f: impl Fn(f64) -> (f64, f64)) -> f64 {
    let mut t = guess;
    for _ in 0..4 {
        let (value, slope) = f(t);
        match value > 0.0 {
            true => high = t,
            false => low = t,
        }
        let next = t - value / slope;
        t = match next > low && next < high {
            true => next,
            false => 0.5 * (low + high),
        };
    }
    t
}

/// The magnetisation of a core of steel, lagging the flux.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Lag {
    at: f64,
    way: f64,
    // The last two steps the flux took, and what the guess at the next
    // is made from: how each step has gone with those either side.
    step: f64,
    before: f64,
    along: f64,
    size: f64,
    // Where it let go between the last sample and the one before.
    past: [Corner; 2],
    let_go: bool,
    // How fast it was to be, squared, where it was guessed to let go
    // in the next two samples.
    guessed: f64,
    // What it did at the last sample, squared: the jumps in its speed
    // and in how fast that changes.
    jumped: f64,
    turned: f64,
}

impl Lag {
    /// The flux at `flux` with nothing lagging it.
    #[inline]
    pub fn rest(&mut self, flux: f64) {
        *self = Self {
            at: flux,
            ..Self::default()
        };
    }

    /// About where the magnetisation would be with the flux at `flux`:
    /// worked at the samples and nowhere between, and not kept.
    #[inline]
    pub fn about(&self, flux: f64, play: f64) -> f64 {
        self.at.clamp(flux - play, flux + play)
    }

    /// Where the magnetisation is once the flux has gone from one
    /// sample's to the next's, with `play` either way before it is
    /// dragged along. With no play it is the flux itself.
    #[inline]
    pub fn next(&mut self, from: f64, flux: f64, play: f64) -> f64 {
        if play <= 0.0 {
            self.rest(flux);
            return flux;
        }
        let step = flux - from;
        // One tone's next step is the last times a number that depends
        // on its pitch, less the one before. The number is the one that
        // did best over the last few.
        self.along = self.along * KEPT + self.step * (step + self.before);
        self.size = self.size * KEPT + self.step * self.step;
        if self.size < 1e-30 {
            (self.along, self.size) = (0.0, 0.0);
        }
        // Nearly always it is well inside its play, or dragged steadily
        // on, and cannot let go within the next two samples: it would
        // have to turn first, and then go through the play twice. There
        // is nothing to look for then.
        let most = 12.0 * step.abs().max(self.step.abs());
        let calm = match self.way == 0.0 {
            true => (flux - self.at).abs() + most <= play,
            false => most <= play && step * self.way > 2.0 * (step - self.step).abs(),
        };
        if calm {
            if self.way != 0.0 {
                self.at = flux - self.way * play;
            }
            let mut lag = self.at;
            if self.let_go {
                lag += self.past[0].rounds(1.0) + self.past[1].rounds(1.0);
                (self.past, self.let_go) = (Default::default(), false);
            }
            (self.before, self.step) = (self.step, step);
            self.jumped = WRONG * WRONG * self.guessed;
            (self.turned, self.guessed) = (0.0, 0.0);
            return lag;
        }
        self.look(from, flux, play)
    }

    /// `next`, for a bend the lag is fed back round. A sound that never
    /// goes as guessed puts the lag out by a good part of a step, which
    /// round a loop rings up without end; so here it is kept near where
    /// the samples alone would have it.
    #[inline]
    pub fn bounded(&mut self, from: f64, flux: f64, play: f64) -> f64 {
        let fastest = self.step.abs().max((flux - from).abs());
        let plain = self.at.clamp(flux - play, flux + play);
        let lag = self.next(from, flux, play);
        let (low, high) = (plain - MOST * fastest, plain + MOST * fastest);
        self.at = self.at.clamp(low, high);
        lag.clamp(low, high)
    }

    // The same where it may turn or let go, now or soon.
    #[inline(never)]
    fn look(&mut self, from: f64, flux: f64, play: f64) -> f64 {
        let step = flux - from;
        let by = match self.size > 0.0 {
            true => (self.along / self.size).clamp(-2.0, 2.0),
            false => 2.0,
        };
        let second = by * step - self.step;
        let third = by * second - step;
        let fourth = by * third - second;

        // How fast the flux moves at a sample is half way between the
        // steps either side.
        let knots = [
            0.5 * (self.step + step),
            0.5 * (step + second),
            0.5 * (second + third),
            0.5 * (third + fourth),
        ];
        let stretch = |n: usize, from: f64, to: f64| Stretch {
            from,
            to,
            starts: knots[n],
            ends: knots[n + 1],
        };
        let went = stretch(0, from, flux).drag(self.at, self.way, play);
        let soon = stretch(1, flux, flux + second).drag(went.at, went.way, play);
        let ahead = flux + second;
        let later = stretch(2, ahead, ahead + third).drag(soon.at, soon.way, play);

        let rounds = |corners: &[Corner; 2], on: f64| corners[0].rounds(on) + corners[1].rounds(on);
        let lag = went.at
            + rounds(&self.past, 1.0)
            + rounds(&went.corners, 0.0)
            + rounds(&soon.corners, -1.0)
            + rounds(&later.corners, -2.0);

        (self.at, self.way) = (went.at, went.way);
        (self.before, self.step) = (self.step, step);
        self.past = went.corners;
        let squared =
            |corners: &[Corner; 2]| -> f64 { corners.iter().map(|c| c.speed * c.speed).sum() };
        let next = squared(&soon.corners);
        self.jumped = squared(&went.corners);
        self.let_go = self.jumped > 0.0;
        if !self.let_go && next == 0.0 {
            // Wrong, and not only early.
            self.jumped = WRONG * WRONG * self.guessed;
        }
        // Two samples off, a quarter as much is done for it.
        self.guessed = next + squared(&later.corners) / 16.0;
        self.turned = went.turned;
        lag
    }

    /// The jumps in its speed at the last sample, in flux a sample, and
    /// in how fast that changes, each squared; or nothing, if there
    /// were none.
    #[inline]
    pub fn broke(&self) -> Option<(f64, f64)> {
        (self.jumped > 0.0 || self.turned > 0.0).then_some((self.jumped, self.turned))
    }

    /// Told that a sample is now `by` times as long as it was.
    pub fn retune(&mut self, by: f64) {
        self.step *= by;
        self.before *= by;
        self.guessed *= by * by;
        (self.along, self.size) = (0.0, 0.0);
        for corner in &mut self.past {
            corner.ago /= by;
            corner.speed *= by;
        }
    }
}

// How long what a bend has lately made of jumps and corners is
// remembered, in seconds.
const LATELY: f64 = 0.05;

/// Where a bend puts what the lag does. A transformer's sound is the
/// flux's change, so where the lag lets go the sound jumps; a coil's is
/// the flux itself, so there it only turns a corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Breaking {
    Jumps,
    Corners,
}

/// The jumps and corners a bend has lately made in the sound, for
/// `Need`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Breaks {
    kind: Breaking,
    // What the lag has rounded off, and what comes after it and is not
    // rounded: the corners beside a jump, the bends beside a corner.
    rounded: f64,
    plain: f64,
    keep: f64,
}

impl Breaks {
    pub fn new(rate: f32, kind: Breaking) -> Self {
        let mut made = Self {
            kind,
            rounded: 0.0,
            plain: 0.0,
            keep: 0.0,
        };
        made.retune(rate);
        made
    }

    pub fn reset(&mut self) {
        (self.rounded, self.plain) = (0.0, 0.0);
    }

    pub fn retune(&mut self, rate: f32) {
        self.keep = (-1.0 / (LATELY * rate as f64)).exp();
    }

    /// One sample more.
    #[inline]
    pub fn ease(&mut self) {
        self.rounded *= self.keep;
        self.plain *= self.keep;
        // Far too little to fold: nought, and not a number so small it
        // slows the processor to a crawl.
        if self.rounded + self.plain < 1e-25 {
            self.reset();
        }
    }

    /// What was rounded off, and what was not, each squared: a jump in
    /// full scales and a corner in full scales a second, or a corner
    /// and a bend in full scales a second a second.
    #[inline]
    pub fn add(&mut self, rounded: f64, plain: f64) {
        self.rounded += rounded / LATELY;
        self.plain += plain / LATELY;
    }

    /// What `Need` is told, for a bend that reaches `up` its curve.
    #[inline]
    pub fn reach(&self, up: f32) -> Reach {
        let (rounded, plain) = (self.rounded.sqrt() as f32, self.plain.sqrt() as f32);
        let smooth = Reach::from(up);
        match self.kind {
            Breaking::Jumps => Reach {
                jumps: rounded,
                corners: plain,
                ..smooth
            },
            Breaking::Corners => Reach {
                rounded,
                bends: plain,
                ..smooth
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The lag worked at the samples and nowhere between.
    fn plainly(at: &mut f64, flux: f64, play: f64) -> f64 {
        *at = at.clamp(flux - play, flux + play);
        *at
    }

    fn swing(i: usize, every: f64) -> f64 {
        (std::f64::consts::TAU * i as f64 / every).sin()
    }

    #[test]
    fn it_follows_once_the_flux_has_moved_through_its_play_and_not_before() {
        // Finely sampled, there is nothing between samples to find.
        let (mut lag, mut at, mut from) = (Lag::default(), 0.0, 0.0);
        let mut worst = 0.0f64;
        for i in 0..40_000 {
            let flux = swing(i, 9_000.0) + 0.3 * swing(i, 1_700.0);
            let want = plainly(&mut at, flux, 0.2);
            worst = worst.max((lag.next(from, flux, 0.2) - want).abs());
            from = flux;
        }
        assert!(worst < 2e-4, "{worst}");
    }

    #[test]
    fn with_no_play_it_is_the_flux_to_the_bit() {
        let (mut lag, mut from) = (Lag::default(), 0.0);
        for i in 0..2_000 {
            let flux = swing(i, 37.0);
            assert_eq!(lag.next(from, flux, 0.0).to_bits(), flux.to_bits());
            assert!(lag.broke().is_none());
            from = flux;
        }
    }

    #[test]
    fn a_swing_that_stays_inside_the_play_leaves_it_standing() {
        // Down to three samples a swing, where a guess along a straight
        // line would run out of the play.
        for every in [3.2, 5.3, 40.0] {
            let (mut lag, mut from) = (Lag::default(), 0.0);
            let mut stood = None;
            for i in 0..4_000 {
                let flux = 0.15 * swing(i, every);
                let at = lag.next(from, flux, 0.2);
                from = flux;
                if i > 200 {
                    assert_eq!(at, *stood.get_or_insert(at), "{every}, sample {i}");
                }
            }
        }
    }

    #[test]
    fn it_lets_go_where_the_flux_does_whichever_samples_it_falls_between() {
        // Each swing falls on other samples than the last. What the lag
        // is a little after it lets go is the same all the same, as is
        // how high it is held after a turn.
        let every = 48.37;
        let (mut lag, mut from) = (Lag::default(), 0.0);
        let mut held = (f64::MAX, f64::MIN);
        for i in 0..20_000 {
            let flux = swing(i, every);
            let at = lag.next(from, flux, 0.2);
            from = flux;
            let turn = (i as f64 / every).fract();
            if i > 1_000 && (0.29..0.31).contains(&turn) {
                held = (held.0.min(at), held.1.max(at));
            }
        }
        assert!((held.0 - 0.8).abs() < 2e-3 && (held.1 - 0.8).abs() < 2e-3);
        // Worked at the samples alone it is out by up to 2e-3.
        assert!(held.1 - held.0 < 2e-5, "{held:?}");
    }

    #[test]
    fn it_says_when_it_lets_go_and_how_fast_it_is_then() {
        let every = 960.0;
        let (mut lag, mut from) = (Lag::default(), 0.0);
        let mut jumps = Vec::new();
        for i in 0..4_800 {
            let flux = swing(i, every);
            lag.next(from, flux, 0.2);
            from = flux;
            match lag.broke() {
                Some((jump, _)) if jump > 0.0 && i > 960 => jumps.push(jump.sqrt()),
                _ => {}
            }
        }
        assert_eq!(jumps.len(), 8, "twice a swing");
        // It lets go 0.4 under the top, where a swing of one is at 0.6
        // and going at 0.8 of its fastest.
        for jump in jumps {
            let want = 0.8 * std::f64::consts::TAU / every;
            assert!((jump / want - 1.0).abs() < 1e-3, "{jump} {want}");
        }
    }

    // The lag stood just inside its play, with the flux running at the
    // edge and stopping short: a corner is guessed at and never comes.
    #[test]
    fn a_guess_that_does_not_come_true_is_owned_up_to() {
        let play = 0.2;
        let mut lag = Lag::default();
        let mut from = 0.0;
        let mut told = 0.0f64;
        let mut bump = 0.0f64;
        for flux in [0.0, 0.04, 0.10, 0.18, 0.18, 0.17, 0.16, 0.16, 0.16] {
            let at = lag.next(from, flux, play);
            from = flux;
            bump = bump.max(at.abs());
            told += lag.broke().map_or(0.0, |(jump, _)| jump);
        }
        assert!(bump > 1e-4, "nothing was guessed: {bump}");
        assert!(told > bump * bump, "{told} for {bump}");
    }

    #[test]
    fn the_rounding_is_whole_and_stops_two_samples_away() {
        assert!((rounding(0.0) - 1.0 / 12.0).abs() < 1e-12);
        for at in [1.0, 2.0] {
            let step = rounding(at - 1e-9) - rounding(at + 1e-9);
            assert!(step.abs() < 1e-8, "a step at {at}");
        }
        assert_eq!(rounding(2.5), 0.0);
    }

    #[test]
    fn it_never_runs_from_the_flux_however_that_moves() {
        let mut seed = 9u32;
        let mut wild = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f64 / (1 << 23) as f64 - 1.0
        };
        let (mut lag, mut from) = (Lag::default(), 0.0);
        for i in 0..200_000 {
            let flux = wild() * if i % 1_000 < 500 { 3.0 } else { 0.01 };
            let play = 0.02 * wild().abs();
            let at = lag.next(from, flux, play);
            // The guess can be wrong by all of a step, and rounding is
            // a twelfth of one.
            assert!((at - flux).abs() < 8.0, "sample {i}: {at} {flux}");
            if i % 777 == 0 {
                lag.retune(if i % 2 == 0 { 2.0 } else { 0.5 });
            }
            from = flux;
        }
    }
}
