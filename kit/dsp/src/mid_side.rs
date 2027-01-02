//! The middle and the sides: taking a left and a right apart into
//! them and putting them back, hearing and weighing either, and
//! filtering one without smearing the picture. `docs/mid-side.md` is
//! why each of these is the way it is; every plugin that works on the
//! two apart uses these and nothing of its own.

use crate::{Bands, LATENCIES_MS, Smooth, Tap};
use std::sync::Arc;

/// The middle and the sides of a left and a right. Halves, so neither
/// is ever louder than the louder side, and so a sound in the middle
/// drives whatever the middle goes into exactly as hard as it would
/// drive one side. A half is a power of two, which a float multiplies
/// by exactly.
#[inline]
pub fn encode(left: f32, right: f32) -> (f32, f32) {
    ((left + right) * 0.5, (left - right) * 0.5)
}

/// The left and the right of a middle and its sides.
#[inline]
pub fn decode(mid: f32, side: f32) -> (f32, f32) {
    (mid + side, mid - side)
}

/// How much of a sound on one side alone turns up on the other, in
/// dB, when the sides come through `gain_db` louder and `degrees`
/// later than the middle. This is the whole of what goes wrong when
/// the two halves are not treated alike, and it is unforgiving: one
/// dB is -25 dB of leak, one degree -41 dB.
pub fn leak_db(gain_db: f32, degrees: f32) -> f32 {
    let g = 10f32.powf(gain_db / 20.0);
    let (sin, cos) = degrees.to_radians().sin_cos();
    // The sides against the middle as a point on a circle: the leak
    // is how far that point is from one, over how far it is from
    // minus one.
    let apart = ((1.0 - g * cos).powi(2) + (g * sin).powi(2)).sqrt();
    let together = ((1.0 + g * cos).powi(2) + (g * sin).powi(2)).sqrt();
    20.0 * (apart / together.max(1e-12)).max(1e-12).log10()
}

/// The low end taken off the sides without turning the picture: for
/// keeping bass in the middle, as a cutting lathe or a club's system
/// wants, or wherever a plugin has to filter one half alone.
///
/// A filter on the sides alone turns their phase against the
/// middle's, and a turn between the two is a leak between left and
/// right at every frequency it reaches (25 degrees is -13 dB). So the
/// sides get a high-pass of a kind (two one-pole stages, which is a
/// Linkwitz-Riley) whose turn of phase can be had with no change of
/// level at all, and the middle gets exactly that: all of its level,
/// and the sides' turn. Then the two differ in level alone, below the
/// corner, which is what was asked for.
///
/// The corner is for setting and leaving. Moved fast, the middle's
/// turn of phase would move with it, and that is heard in mono, where
/// a filter on the sides alone never is.
#[derive(Debug, Clone, Copy)]
pub struct SideCut {
    rate: f32,
    // How much of the way each stage goes in a sample: nought is off.
    go: f64,
    side: [f64; 2],
    mid: f64,
}

impl SideCut {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            go: 0.0,
            side: [0.0; 2],
            mid: 0.0,
        }
    }

    /// Sides below `hz` are turned down. At nought it does nothing,
    /// to the sample.
    pub fn set(&mut self, hz: f32) {
        let g = (std::f64::consts::PI * (hz as f64).clamp(0.0, self.rate as f64 * 0.45)
            / self.rate as f64)
            .tan();
        self.go = g / (1.0 + g);
    }

    pub fn reset(&mut self) {
        (self.side, self.mid) = ([0.0; 2], 0.0);
    }

    /// The middle and the sides, in and out.
    #[inline]
    pub fn next(&mut self, mid: f32, side: f32) -> (f32, f32) {
        if self.go == 0.0 {
            return (mid, side);
        }
        let go = self.go;
        // What is under the corner, by one stage.
        let low = |x: f64, kept: &mut f64| {
            let step = (x - *kept) * go;
            let low = step + *kept;
            *kept = low + step;
            low
        };
        let once = side as f64 - low(side as f64, &mut self.side[0]);
        let twice = once - low(once, &mut self.side[1]);
        // What is over the corner less what is under it: every
        // frequency at its own level, turned as the sides were.
        let turned = mid as f64 - 2.0 * low(mid as f64, &mut self.mid);
        (turned as f32, twice as f32)
    }
}

/// The same guard falling faster, by `N` second order stages for each
/// 24 dB an octave: the sides go through all of them twice, which is
/// the Linkwitz-Riley of that order, and the middle through the turn of
/// phase that adds up to, once a stage, again with all of its level.
/// Heard against `SideCut`, more of the sides is left over the corner
/// and less of them under it, and the pair is turned further, the two
/// halves still alike. Its stages are what is flat up to a corner, of
/// twice as many poles as there are stages.
///
/// Its memory is in doubles: a corner this low under a high rate is
/// where singles hiss (`docs/quality.md`, "Doubles").
#[derive(Debug, Clone, Copy)]
struct SteepCut<const N: usize> {
    rate: f32,
    go: [[f64; 3]; N],
    damped: [f64; N],
    side: [[[f64; 2]; 2]; N],
    mid: [[f64; 2]; N],
}

// How far round from flat the poles of stage `k` of `n` stand, as an
// angle: evenly spread, and so what is flat up to its corner.
fn stood(k: usize, n: usize) -> f64 {
    std::f64::consts::PI * (2 * k + 1) as f64 / (4 * n) as f64
}

impl<const N: usize> SteepCut<N> {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            go: [[0.0; 3]; N],
            damped: std::array::from_fn(|k| 2.0 * stood(k, N).sin()),
            side: [[[0.0; 2]; 2]; N],
            mid: [[0.0; 2]; N],
        }
    }

    fn set(&mut self, hz: f32) {
        let hz = (hz as f64).clamp(0.0, self.rate as f64 * 0.45);
        let g = (std::f64::consts::PI * hz / self.rate as f64).tan();
        for (go, damped) in self.go.iter_mut().zip(self.damped) {
            let first = 1.0 / (1.0 + g * (g + damped));
            *go = [first, g * first, g * g * first];
        }
    }

    fn reset(&mut self) {
        (self.side, self.mid) = ([[[0.0; 2]; 2]; N], [[0.0; 2]; N]);
    }

    #[inline]
    fn next(&mut self, mid: f32, side: f32) -> (f32, f32) {
        let (mut turned, mut over) = (mid as f64, side as f64);
        for k in 0..N {
            let (go, damped) = (self.go[k], self.damped[k]);
            // What is round the corner and what is under it.
            let stage = |x: f64, kept: &mut [f64; 2]| {
                let push = x - kept[1];
                let round = go[0] * kept[0] + go[1] * push;
                let under = kept[1] + go[1] * kept[0] + go[2] * push;
                *kept = [2.0 * round - kept[0], 2.0 * under - kept[1]];
                (round, under)
            };
            for kept in &mut self.side[k] {
                let (round, under) = stage(over, kept);
                over = over - damped * round - under;
            }
            let (round, _) = stage(turned, &mut self.mid[k]);
            turned -= 2.0 * damped * round;
        }
        (turned as f32, over as f32)
    }
}

// How long one slope takes to give way to the other, in seconds, once
// the one coming in has heard enough to be right.
const CROSS: f32 = 0.02;
// How long that is, in turns of the corner: a stage forgets that it
// started from nothing in about one, to under a thousandth.
const WARM_TURNS: f32 = 1.2;

/// The slopes there are (`kit::sides_slope`), by the choice's number.
const GENTLE: usize = 0;
const STEEP: usize = 1;

/// The guard as it plays, at any of its slopes. While the slope changes
/// two run, and one is faded to the other; at any other time only one
/// does.
#[derive(Debug, Clone, Copy)]
struct Guard {
    rate: f32,
    hz: f32,
    gentle: SideCut,
    steep: SteepCut<1>,
    steepest: SteepCut<2>,
    slope: usize,
    // The slope being left, while `left` counts.
    was: usize,
    // Samples left of a change of slope, and how many of them, the
    // last, are the crossing.
    left: u32,
    cross: u32,
    // Whether anything has gone through since it was set back.
    begun: bool,
}

impl Guard {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            hz: 0.0,
            gentle: SideCut::new(rate),
            steep: SteepCut::new(rate),
            steepest: SteepCut::new(rate),
            slope: GENTLE,
            was: GENTLE,
            left: 0,
            cross: (rate * CROSS).max(1.0) as u32,
            begun: false,
        }
    }

    fn reset(&mut self) {
        self.gentle.reset();
        self.steep.reset();
        self.steepest.reset();
        (self.left, self.begun) = (0, false);
    }

    fn set(&mut self, hz: f32, slope: usize) {
        if hz <= 0.0 {
            self.reset();
        }
        self.hz = hz;
        self.gentle.set(hz);
        self.steep.set(hz);
        self.steepest.set(hz);
        // A change asked for in the middle of one waits for its end:
        // this is called again before then.
        if slope == self.slope || self.left > 0 {
            return;
        }
        (self.was, self.slope) = (self.slope, slope);
        match slope {
            GENTLE => self.gentle.reset(),
            STEEP => self.steep.reset(),
            _ => self.steepest.reset(),
        }
        if self.begun {
            self.left = (self.rate * WARM_TURNS / hz) as u32 + self.cross;
        }
    }

    #[inline]
    fn at(&mut self, slope: usize, mid: f32, side: f32) -> (f32, f32) {
        match slope {
            GENTLE => self.gentle.next(mid, side),
            STEEP => self.steep.next(mid, side),
            _ => self.steepest.next(mid, side),
        }
    }

    #[inline]
    fn next(&mut self, mid: f32, side: f32) -> (f32, f32) {
        if self.hz <= 0.0 {
            return (mid, side);
        }
        self.begun = true;
        let to = self.at(self.slope, mid, side);
        if self.left == 0 {
            return to;
        }
        let from = self.at(self.was, mid, side);
        let old = (self.left as f32 / self.cross as f32).min(1.0);
        self.left -= 1;
        (to.0 + (from.0 - to.0) * old, to.1 + (from.1 - to.1) * old)
    }
}

// Two all-passes whose turns stay a quarter of a turn apart, each of two
// first order stages, whose corners these are as parts of the guard's.
// Within 1.4 degrees from an eighth of the guard's corner to half as
// much again as it, which is where there is anything to add. The first
// is what the sound goes through: it turns the less of the two.
const QUARTER: [[f64; 2]; 2] = [[0.254_389, 2.978_096], [0.062_995, 0.737_505]];
// How long the slower of those takes to forget it started from nothing,
// in turns of the guard's corner.
const QUARTER_WARMS: f32 = 12.0;

/// What becomes of the bass the guard takes off the sides, where it is
/// not simply gone: put into the middle, or heard by itself.
///
/// Put in as it is, it would add to a bass on the left and take from one
/// on the right, and a bass that is opposite on the two sides would go
/// in as loud as it is and one in step with the middle twice over. So it
/// goes in a quarter of a turn from what is there, and then the two add
/// as powers do whichever way round they were: the bass is as strong
/// over both speakers as before the guard, wherever it stood. Everything
/// is turned a little for it, the middle and the sides alike.
#[derive(Debug, Clone, Copy)]
struct MadeUp {
    rate: f32,
    // The sides again, turned as the guard turns the middle: less what
    // the guard leaves of them, that is what it took.
    whole: Guard,
    go: [[f64; 2]; 2],
    mid: [[f64; 2]; 2],
    side: [[f64; 2]; 2],
    low: [[f64; 2]; 2],
    amount: Smooth,
    much: f32,
    alone: bool,
    // How much of what is under the corner is taken: all of it is one.
    gone: Smooth,
    share: f32,
    // How far across to the turned sound, and to what is taken alone.
    in_place: f32,
    heard: f32,
    // Samples before it has heard enough to be faded to.
    warms: u32,
    step: f32,
}

impl MadeUp {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            whole: Guard::new(rate),
            go: [[0.0; 2]; 2],
            mid: [[0.0; 2]; 2],
            side: [[0.0; 2]; 2],
            low: [[0.0; 2]; 2],
            amount: Smooth::new(0.0, 20.0, rate),
            much: 0.0,
            alone: false,
            gone: Smooth::new(1.0, 20.0, rate),
            share: 1.0,
            in_place: 0.0,
            heard: 0.0,
            warms: 0,
            step: 1.0 / (rate * CROSS).max(1.0),
        }
    }

    fn reset(&mut self) {
        self.whole.reset();
        (self.mid, self.side, self.low) = ([[0.0; 2]; 2], [[0.0; 2]; 2], [[0.0; 2]; 2]);
        // From its first sample it is what was asked for.
        self.amount.snap(self.much);
        self.gone.snap(self.share);
        self.in_place = (self.much > 0.0) as u8 as f32;
        self.heard = self.alone as u8 as f32;
        self.warms = 0;
    }

    fn is_wanted(&self) -> bool {
        self.much > 0.0 || self.alone || self.share < 1.0
    }

    // Whether there is anything to work out: wanted, or on its way out.
    #[inline]
    fn is_on(&self) -> bool {
        self.is_wanted() || self.in_place > 0.0 || self.heard > 0.0 || self.gone.get() < 1.0
    }

    fn set(&mut self, hz: f32, slope: usize, begun: bool) {
        if hz <= 0.0 || !self.is_on() {
            self.whole.set(0.0, slope);
            self.reset();
            return;
        }
        let was_off = self.whole.hz <= 0.0;
        self.whole.set(hz, slope);
        for (go, parts) in self.go.iter_mut().zip(QUARTER) {
            *go = parts.map(|part| {
                let hz = (hz as f64 * part).min(self.rate as f64 * 0.45);
                let g = (std::f64::consts::PI * hz / self.rate as f64).tan();
                (g - 1.0) / (g + 1.0)
            });
        }
        if was_off {
            self.reset();
            if begun {
                (self.in_place, self.heard) = (0.0, 0.0);
                self.gone.snap(1.0);
                self.warms = (self.rate * QUARTER_WARMS / hz) as u32;
            }
        }
    }

    /// The middle and the sides as the guard left them, what it took
    /// from the sides, and what comes of them.
    #[inline]
    fn next(&mut self, mid: f32, side: f32, taken: f32) -> (f32, f32) {
        let turn = |x: f32, go: &[f64; 2], kept: &mut [[f64; 2]; 2]| {
            let mut x = x as f64;
            for (go, kept) in go.iter().zip(kept.iter_mut()) {
                let y = go * (x - kept[1]) + kept[0];
                *kept = [x, y];
                x = y;
            }
            x as f32
        };
        let amount = self.amount.next(self.much);
        if self.warms == 0 {
            self.gone.next(self.share);
        }
        // Some of it put back where it was taken from, which is in step
        // with what is left there, so the level is all that moves. What
        // the sides have lost by then is the root of this much of their
        // power.
        let gone = self.gone.get();
        let side = side + taken * (1.0 - gone);
        let lost = (gone * (2.0 - gone)).sqrt();
        let low = turn(taken * lost, &self.go[1], &mut self.low) * amount;
        let taken = taken * gone;
        let made = (
            turn(mid, &self.go[0], &mut self.mid) + low,
            turn(side, &self.go[0], &mut self.side),
        );
        if self.warms > 0 {
            self.warms -= 1;
            return (mid, side);
        }
        let toward = |at: f32, on: bool| match on {
            true => (at + self.step).min(1.0),
            false => (at - self.step).max(0.0),
        };
        self.in_place = toward(self.in_place, self.much > 0.0);
        self.heard = toward(self.heard, self.alone);
        let (to, heard) = (self.in_place, self.heard);
        let (mid, side) = (mid + (made.0 - mid) * to, side + (made.1 - side) * to);
        (mid - mid * heard, side + (taken - side) * heard)
    }
}

/// Which of the two is heard.
pub const BOTH: usize = 0;
pub const MID: usize = 1;
pub const SIDE: usize = 2;

/// The gains for the middle and the sides at `balance`, from -1 (the
/// middle alone) through 0 (both, untouched) to 1 (the sides alone),
/// hearing `listen`. One control turns the other half down; neither is
/// ever turned up, so the output level is still the output's to set.
pub fn mid_side_gains(balance: f32, listen: usize) -> (f32, f32) {
    let b = balance.clamp(-1.0, 1.0);
    // Squared, so the first half of the travel is gentle.
    let down = |by: f32| (1.0 - by.max(0.0)).powi(2);
    let (mid, side) = (down(b), down(-b));
    match listen {
        MID => (mid, 0.0),
        SIDE => (0.0, side),
        _ => (mid, side),
    }
}

// What lies under a corner at `hz`, as a filter with no turn of phase
// `half` samples long either way: tap `n` samples from its middle. It
// is what the guard takes from the sides: one over one and the pitch
// against the corner to the power of two, four or eight, by the slope.
// Its shape in time is a decay either way, and past the first slope one
// that turns as it goes, or two of those. The taps kept add up to one,
// so the lowest note is taken whole however much of the decay there was
// room for. Nought is none.
fn under(hz: f32, slope: usize, rate: f32, half: usize) -> impl Fn(usize) -> f64 {
    let fall = std::f64::consts::TAU * hz as f64 / rate as f64;
    let tap = move |n: usize| {
        let t = fall * n as f64;
        let part = |angle: f64| {
            let (sin, cos) = angle.sin_cos();
            (-t * sin).exp() * (angle + t * cos).sin()
        };
        match slope {
            GENTLE => (-t).exp(),
            STEEP => part(stood(0, 1)),
            _ => part(stood(0, 2)) + part(stood(1, 2)),
        }
    };
    let kept = tap(0) + 2.0 * (1..=half).map(tap).sum::<f64>();
    let scale = if hz > 0.0 { 1.0 / kept } else { 0.0 };
    move |n| scale * tap(n)
}

/// The same, eased so a solo or a move of the balance does not click.
pub struct MidSide {
    mid: Smooth,
    side: Smooth,
    cut: Guard,
    made: MadeUp,
    // For a render at any cost: the guard with no turn of phase, the
    // corner and the slope it was last given, and the rate.
    straight: Option<(Bands, (f32, usize))>,
    rate: f32,
    // Whether anything has been weighed since it was set back.
    begun: bool,
    // Where an editor sees what goes into the guard, while one is open.
    seen: Option<Arc<Tap>>,
    // Whether the guard is on, made up for or not.
    guards: bool,
}

impl MidSide {
    pub fn new(rate: f32) -> Self {
        Self {
            mid: Smooth::new(1.0, 20.0, rate),
            side: Smooth::new(1.0, 20.0, rate),
            cut: Guard::new(rate),
            made: MadeUp::new(rate),
            straight: None,
            rate,
            begun: false,
            seen: None,
            guards: false,
        }
    }

    /// For a render at any cost (`docs/quality.md`): the guard for
    /// bass on the sides done with no turn of phase at all. The sides
    /// lose exactly what the guard takes from them when playing, and the
    /// middle is not turned to match, because there is no turn to match: it only
    /// waits. That costs latency, which `delay` then says, so this is
    /// for `prepare`, with the two settings as they stand; a corner of nought
    /// leaves the guard as it is when playing. Allocates.
    pub fn straighten(&mut self, hz: f32, slope: usize) {
        self.straight = (hz > 0.0).then(|| {
            // What is under the corner, as a filter with no turn of
            // phase, is a decay either side of the middle. Five of its
            // time constants are all but all of it. A steeper one's
            // are longer, and seven are kept: it is held to what it
            // takes further down.
            let kept = match slope {
                GENTLE => 5.0,
                STEEP => 7.0 / stood(0, 1).sin() as f32,
                _ => 7.0 / stood(0, 2).sin() as f32,
            };
            let reach_ms = kept * 1000.0 / (std::f32::consts::TAU * hz);
            let ms = LATENCIES_MS
                .into_iter()
                .find(|ms| *ms as f32 >= reach_ms)
                .unwrap_or(LATENCIES_MS[LATENCIES_MS.len() - 1]);
            let half = (ms as f32 * 0.001 * self.rate).round() as usize;
            let taken = under(hz, slope, self.rate, half);
            (Bands::shaped(self.rate, ms, taken), (hz, slope))
        });
    }

    /// How late `weigh` is, in samples: nought unless straightened.
    pub fn delay(&self) -> usize {
        self.straight.as_ref().map_or(0, |(bands, _)| bands.delay())
    }

    /// Where the guard for bass on the sides sits (`kit::sides_from`)
    /// and how fast it falls (`kit::sides_slope`): below `hz` the sides
    /// are taken away, at 12 dB an octave, 24 or 48. Nought is
    /// no guard, and then `weigh` leaves the very samples. Once a
    /// block: it is a corner that is set and left. The slope can be
    /// changed while it plays: one is faded to the other.
    pub fn guard(&mut self, hz: f32, slope: usize) {
        self.guards = hz > 0.0;
        self.made.set(hz, slope, self.begun);
        if let Some((bands, was)) = &mut self.straight {
            // Moved while rendering, the straight guard follows, as
            // late as it was made: at nought it passes everything.
            bands.shape_on();
            let now = (hz, slope);
            if now != *was && bands.reshape(under(hz, slope, self.rate, bands.delay())) {
                *was = now;
            }
            return;
        }
        self.cut.set(hz, slope);
    }

    /// How much of the bass on the sides the guard takes
    /// (`kit::sides_taken`), from none to one, all of it. Short of all of
    /// it the sides under the corner are turned down that far and no
    /// further, in step with the middle as ever, and what is made up is
    /// the power they lost. Once a block, before `guard`. At all of it
    /// nothing is done, to the sample.
    pub fn take(&mut self, share: f32) {
        self.made.share = share.clamp(0.0, 1.0);
    }

    /// What becomes of the bass the guard takes: how much of it goes
    /// into the middle (`kit::sides_makeup`), from none through one, the
    /// power the sides lost, to two; and whether it is heard `alone`, on
    /// the sides it was taken from (`Block::hearing_guard`). Once a
    /// block, before `guard`. At none and not alone nothing is done, to
    /// the sample.
    pub fn make_up(&mut self, amount: f32, alone: bool) {
        (self.made.much, self.made.alone) = (amount.max(0.0), alone);
    }

    /// Where what would go out with no guard is written, for an editor
    /// to draw beside what does (`Block::guarded`): both halves as they
    /// come in, weighed as they are weighed after it. Once a block.
    /// Nothing is written with the guard off, there being no difference.
    pub fn watch(&mut self, tap: Option<&Arc<Tap>>) {
        let same = match (&self.seen, tap) {
            (Some(was), Some(tap)) => Arc::ptr_eq(was, tap),
            (was, tap) => was.is_none() && tap.is_none(),
        };
        if !same {
            self.seen = tap.cloned();
        }
    }

    /// Forgets the sound the guard has heard.
    pub fn reset(&mut self) {
        self.begun = false;
        self.made.reset();
        self.cut.reset();
        if let Some((bands, _)) = &mut self.straight {
            bands.reset();
        }
    }

    /// The last thing done to the two halves: the guard, then the
    /// balance and the solo.
    #[inline]
    pub fn weigh(&mut self, mid: f32, side: f32, balance: f32, listen: usize) -> (f32, f32) {
        self.begun = true;
        let makes = self.made.whole.hz > 0.0;
        let came = (mid, side);
        let (mid, side) = match &mut self.straight {
            // What is under the corner is taken from the sides, and
            // the middle waits as long.
            Some((bands, _)) => {
                let (mid, over) = (bands.wait(0, mid), bands.next(0, side, 0.0));
                // Kept up whether it is used or not, so that it is
                // there when it is.
                let whole = bands.wait(1, side);
                match makes {
                    true => self.made.next(mid, over, whole - over),
                    false => (mid, over),
                }
            }
            None if makes => {
                let (mid, over) = self.cut.next(mid, side);
                let (whole, _) = self.made.whole.next(side, 0.0);
                self.made.next(mid, over, whole - over)
            }
            None => self.cut.next(mid, side),
        };
        // What is taken is on the sides, and is heard whichever half was.
        let (balance, listen) = match self.made.alone && makes {
            true => (0.0, BOTH),
            false => (balance, listen),
        };
        let (mid_gain, side_gain) = self.next(balance, listen);
        if self.guards
            && let Some(seen) = &self.seen
        {
            seen.write(came.0 * mid_gain, came.1 * side_gain);
        }
        (mid * mid_gain, side * side_gain)
    }

    /// One frame's gains for the middle and the sides.
    #[inline]
    pub fn next(&mut self, balance: f32, listen: usize) -> (f32, f32) {
        let (mid, side) = mid_side_gains(balance, listen);
        (self.mid.next(mid), self.side.next(side))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_into_the_guard_is_seen_as_it_would_have_gone_out() {
        // A note under the guard on both halves: what is seen has all of
        // it, weighed as what goes out is, and what goes out does not.
        let tap = Arc::new(Tap::new(4_800));
        let low = |i: usize| (std::f32::consts::TAU * 50.0 * i as f32 / 48_000.0).sin();
        let loud = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        for (balance, on_sides) in [(0.0, 1.0), (1.0, mid_side_gains(1.0, BOTH).1)] {
            let mut halves = MidSide::new(48_000.0);
            halves.watch(Some(&tap));
            halves.guard(400.0, STEEP);
            let mut out = Vec::new();
            for i in 0..48_000 {
                out.push(halves.weigh(0.0, 0.5 * low(i), balance, BOTH).1);
            }
            let (mut mid, mut side) = (Vec::new(), Vec::new());
            tap.read(&mut mid, &mut side);
            let whole = 0.5 * on_sides / 2f32.sqrt();
            let seen = loud(&side) / whole;
            assert!((seen - 1.0).abs() < 0.01, "{seen} seen at {balance}");
            assert_eq!(loud(&mid), 0.0, "at {balance}");
            let left = loud(&out[43_200..]) / whole;
            assert!(left < 0.02, "{left} of it went out at {balance}");
        }
        // Nothing is written with the guard off, or with nobody looking.
        let before = tap.written();
        let mut halves = MidSide::new(48_000.0);
        halves.watch(Some(&tap));
        halves.guard(0.0, STEEP);
        halves.weigh(0.1, 0.1, 0.0, BOTH);
        halves.guard(400.0, STEEP);
        halves.watch(None);
        halves.weigh(0.1, 0.1, 0.0, BOTH);
        assert_eq!(tap.written(), before);
    }

    #[test]
    fn apart_and_back_together_is_the_sound_it_was() {
        let pairs = [
            (0.3, -0.7),
            (1.0, 1.0),
            (-0.25, 0.25),
            (0.123_456, 0.654_321),
        ];
        for (left, right) in pairs {
            let (mid, side) = encode(left, right);
            let (l, r) = decode(mid, side);
            // To the last bit or two of a float: 140 dB down.
            assert!((l - left).abs() < 2e-7 && (r - right).abs() < 2e-7);
            assert!(mid.abs() <= left.abs().max(right.abs()));
            assert!(side.abs() <= left.abs().max(right.abs()));
        }
        // A sound in the middle is in the middle at its own level.
        assert_eq!(encode(0.8, 0.8), (0.8, 0.0));
        assert_eq!(encode(0.8, -0.8), (0.0, 0.8));
    }

    #[test]
    fn a_mismatch_between_the_halves_leaks_as_gerzon_tabled_it() {
        // Michael Gerzon, Studio Sound, July 1986, for level; the
        // tangent of half the angle for phase.
        let cases = [
            (1.0, 0.0, -24.8),
            (-1.0, 0.0, -24.8),
            (3.0, 0.0, -15.3),
            (6.0, 0.0, -9.6),
            (0.1, 0.0, -44.8),
            (0.0, 1.0, -41.2),
            (0.0, 25.0, -13.1),
            (0.0, 90.0, 0.0),
        ];
        for (gain, degrees, want) in cases {
            let got = leak_db(gain, degrees);
            assert!((got - want).abs() < 0.1, "{gain} dB, {degrees} deg: {got}");
        }
    }

    // How the middle and the sides each come through a `SideCut` at
    // `hz`: (level, phase in degrees) for each.
    fn through_cut(corner: f32, hz: f32) -> ((f32, f32), (f32, f32)) {
        let rate = 48_000.0;
        let mut cut = SideCut::new(rate);
        cut.set(corner);
        let n = 96_000;
        let (mut mid, mut side) = ([0.0f64; 2], [0.0f64; 2]);
        for i in 0..n {
            let turn = std::f64::consts::TAU * hz as f64 * i as f64 / rate as f64;
            let x = turn.sin() as f32;
            let (m, s) = cut.next(x, x);
            // Once it has settled, what is in step with the tone and
            // what is a quarter turn from it.
            if i >= n / 2 {
                mid = [
                    mid[0] + m as f64 * turn.sin(),
                    mid[1] + m as f64 * turn.cos(),
                ];
                side = [
                    side[0] + s as f64 * turn.sin(),
                    side[1] + s as f64 * turn.cos(),
                ];
            }
        }
        let polar = |[re, im]: [f64; 2]| {
            let level = re.hypot(im) / (n / 4) as f64;
            (level as f32, im.atan2(re).to_degrees() as f32)
        };
        (polar(mid), polar(side))
    }

    #[test]
    fn the_sides_lose_their_low_end_and_the_picture_does_not_turn() {
        for corner in [60.0, 120.0, 300.0] {
            // Whole numbers of cycles in the second measured.
            for hz in [20.0, 60.0, 120.0, 300.0, 1000.0, 8000.0] {
                let ((mid, mid_turn), (side, side_turn)) = through_cut(corner, hz);
                // The middle keeps its level at every frequency.
                assert!((mid - 1.0).abs() < 1e-3, "{corner} at {hz}: mid {mid}");
                // And the two are turned alike, to half a degree.
                let apart = (mid_turn - side_turn + 540.0).rem_euclid(360.0) - 180.0;
                assert!(apart.abs() < 0.5, "{corner} at {hz}: {apart} degrees apart");
                // The sides are 6 dB down at the corner, far down
                // under it and whole well over it.
                if hz == corner {
                    assert!((side - 0.5).abs() < 0.01, "{corner}: {side} at the corner");
                }
                if hz >= corner * 8.0 {
                    assert!(side > 0.97, "{corner} at {hz}: {side}");
                }
                if hz <= corner / 3.0 {
                    assert!(side < 0.12, "{corner} at {hz}: {side}");
                }
            }
        }
    }

    #[test]
    fn at_no_corner_it_is_not_there() {
        let mut cut = SideCut::new(48_000.0);
        cut.set(0.0);
        for i in 0..1000 {
            let (m, s) = ((i as f32 * 0.37).sin(), (i as f32 * 0.11).cos());
            assert_eq!(cut.next(m, s), (m, s));
        }
    }

    #[test]
    fn the_balance_turns_one_down_and_never_the_other_up() {
        let cases = [
            (0.0, BOTH, (1.0, 1.0)),
            (1.0, BOTH, (0.0, 1.0)),
            (-1.0, BOTH, (1.0, 0.0)),
            (0.5, BOTH, (0.25, 1.0)),
            (-0.5, BOTH, (1.0, 0.25)),
            (0.0, MID, (1.0, 0.0)),
            (0.0, SIDE, (0.0, 1.0)),
            (0.5, MID, (0.25, 0.0)),
            (9.0, BOTH, (0.0, 1.0)),
        ];

        for (balance, listen, want) in cases {
            assert_eq!(mid_side_gains(balance, listen), want, "{balance} {listen}");
        }
    }

    #[test]
    fn a_solo_comes_in_without_a_step() {
        let mut eased = MidSide::new(48_000.0);
        let first = eased.next(0.0, MID);
        let later = (0..9600).fold((0.0, 0.0), |_, _| eased.next(0.0, MID));

        assert!(first.1 > 0.99, "{first:?}");
        assert!(later.1 < 0.001 && later.0 > 0.999, "{later:?}");
    }

    #[test]
    fn weighing_guards_the_bass_and_at_rest_leaves_the_very_samples() {
        let mut halves = MidSide::new(48_000.0);
        // No guard, no balance, both heard: nothing is done at all.
        (0..64).for_each(|i| {
            let (m, s) = (i as f32 * 0.01, 0.3 - i as f32 * 0.02);
            assert_eq!(halves.weigh(m, s, 0.0, BOTH), (m, s));
        });
        // With the guard at 200 Hz a 50 Hz side is 20 dB down or more.
        halves.guard(200.0, 0);
        let loud = (0..48_000).fold(0.0f32, |loud, i| {
            let x = (std::f32::consts::TAU * 50.0 * i as f32 / 48_000.0).sin();
            let (_, side) = halves.weigh(0.0, x, 0.0, BOTH);
            if i > 24_000 {
                loud.max(side.abs())
            } else {
                loud
            }
        });
        assert!(loud < 0.1, "{loud}");
        // Taken off again, it is nothing again.
        halves.guard(0.0, 0);
        assert_eq!(halves.weigh(0.25, -0.5, 0.0, BOTH), (0.25, -0.5));
    }

    // How loud a tone at `hz` on the sides comes out, and how far the
    // middle is from itself as late as `delay` says.
    fn through(halves: &mut MidSide, hz: f32) -> (f32, f32) {
        let late = halves.delay();
        let tone = |i: usize| (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin();
        let n = 48_000;
        (0..n).fold((0.0f32, 0.0f32), |(loud, off), i| {
            let (mid, side) = halves.weigh(tone(i) * 0.5, tone(i), 0.0, BOTH);
            match i > n / 2 {
                true => (
                    loud.max(side.abs()),
                    off.max((mid - tone(i - late) * 0.5).abs()),
                ),
                false => (loud, off),
            }
        })
    }

    #[test]
    fn straightened_the_guard_takes_the_same_from_the_sides_and_turns_nothing() {
        for (corner, slope) in [60.0f32, 120.0, 250.0]
            .into_iter()
            .flat_map(|hz| [(hz, 0), (hz, 1), (hz, 2)])
        {
            let mut playing = MidSide::new(48_000.0);
            playing.guard(corner, slope);
            let mut render = MidSide::new(48_000.0);
            render.straighten(corner, slope);
            render.guard(corner, slope);
            assert!(render.delay() > 0);
            for hz in [corner / 2.0, corner, corner * 2.0, 3000.0] {
                let (as_played, _) = through(&mut playing, hz);
                let (straight, off) = through(&mut render, hz);
                // The same level from the sides, to a third of a dB.
                // The steepest is longer in time than there is room for
                // under 73 Hz, and is held to what that costs: nothing
                // over 60 dB down.
                let room = if slope == 2 { 0.001 } else { 0.0 };
                assert!(
                    (straight - as_played).abs() < as_played * 0.04 + room,
                    "slope {slope}, {corner} Hz corner, {hz} Hz: {straight} for {as_played}"
                );
                // And the middle is the middle, only later.
                assert!(
                    off < 1e-6,
                    "{corner} Hz corner, {hz} Hz: the middle is off by {off}"
                );
            }
        }
    }

    #[test]
    fn straightened_the_sides_keep_their_phase_above_the_corner() {
        // A high tone on the sides comes out where it went in, only
        // later: with the turn `SideCut` gives, it would not.
        let mut render = MidSide::new(48_000.0);
        render.straighten(120.0, 0);
        render.guard(120.0, 0);
        let late = render.delay();
        let tone = |i: usize| (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin();
        let off = (0..24_000).fold(0.0f32, |off, i| {
            let (_, side) = render.weigh(0.0, tone(i), 0.0, BOTH);
            if i > 12_000 {
                off.max((side - tone(i - late)).abs())
            } else {
                off
            }
        });
        assert!(off < 0.02, "the sides at 1 kHz are off by {off}");
        // A corner of nought is not straightened: nothing to wait for.
        let mut none = MidSide::new(48_000.0);
        none.straighten(0.0, 0);
        assert_eq!(none.delay(), 0);
    }

    #[test]
    fn a_straight_guard_moved_while_it_renders_follows_as_late_as_it_was() {
        let mut render = MidSide::new(48_000.0);
        render.straighten(120.0, 0);
        let late = render.delay();
        // Taken off: after the crossing the sides pass whole, as late.
        for _ in 0..200 {
            render.guard(0.0, 0);
            (0..64).for_each(|_| {
                render.weigh(0.0, 0.5, 0.0, BOTH);
            });
        }
        assert_eq!(render.delay(), late);
        assert_eq!(render.weigh(0.0, 0.5, 0.0, BOTH).1, 0.5);
    }

    // How the middle and the sides each come through the guard at
    // `corner`, as (level, phase in degrees), at a tone of `hz`.
    fn through_guard(corner: f32, slope: usize, hz: f32) -> ((f64, f64), (f64, f64)) {
        let rate = 48_000.0;
        let mut halves = MidSide::new(rate);
        halves.guard(corner, slope);
        let n = 96_000;
        let mut sums = [[0.0f64; 2]; 2];
        for i in 0..n {
            let turn = std::f64::consts::TAU * hz as f64 * i as f64 / rate as f64;
            let x = turn.sin() as f32;
            let (m, s) = halves.weigh(x, x, 0.0, BOTH);
            if i >= n / 2 {
                for (sum, y) in sums.iter_mut().zip([m, s]) {
                    sum[0] += y as f64 * turn.sin();
                    sum[1] += y as f64 * turn.cos();
                }
            }
        }
        let [mid, side] = sums.map(|[re, im]| {
            let level = re.hypot(im) / (n / 4) as f64;
            (20.0 * level.log10(), im.atan2(re).to_degrees())
        });
        (mid, side)
    }

    #[test]
    fn the_steeper_guards_fall_24_and_48_db_an_octave_and_the_picture_does_not_turn() {
        for corner in [60.0f32, 120.0, 300.0] {
            // Down at the corner, an octave under it, two under it,
            // and an octave over: what a Linkwitz-Riley of the fourth
            // order is and one of the eighth, to a tenth of a dB.
            let cases = [
                (1, 1.0, -6.02),
                (1, 0.5, -24.61),
                (1, 0.25, -48.2),
                (1, 2.0, -0.53),
                (2, 1.0, -6.02),
                (2, 0.5, -48.2),
                (2, 0.25, -96.3),
                (2, 2.0, -0.03),
            ];
            for (slope, times, want) in cases {
                let hz = corner * times;
                let ((mid, mid_turn), (side, side_turn)) = through_guard(corner, slope, hz);
                assert!((side - want).abs() < 0.1, "{corner} at {hz}: {side} dB");
                assert!(mid.abs() < 0.01, "{corner} at {hz}: the middle is {mid} dB");
                let apart = (mid_turn - side_turn + 540.0).rem_euclid(360.0) - 180.0;
                assert!(apart.abs() < 0.5, "{corner} at {hz}: {apart} degrees apart");
            }
            // The one that was there falls half as fast.
            let (_, (gentle, _)) = through_guard(corner, 0, corner * 0.25);
            assert!((gentle + 24.6).abs() < 0.1, "{corner}: {gentle} dB");
        }
    }

    // What comes out with the slope changed at sample 24,000 of a tone
    // on both halves, and what the two slopes give when left alone.
    fn changed(hz: f32, was: usize, to: usize) -> [Vec<(f32, f32)>; 3] {
        let run = |slope: &dyn Fn(usize) -> usize| {
            let mut halves = MidSide::new(48_000.0);
            (0..48_000)
                .map(|i| {
                    if i % 64 == 0 {
                        halves.guard(120.0, slope(i));
                    }
                    let turns = hz as f64 * i as f64 / 48_000.0;
                    let x = (std::f64::consts::TAU * turns.fract()).sin() as f32 * 0.5;
                    halves.weigh(x, x, 0.0, BOTH)
                })
                .collect()
        };
        [
            run(&|i| if i >= 24_000 { to } else { was }),
            run(&|_| was),
            run(&|_| to),
        ]
    }

    #[test]
    fn changing_the_slope_while_it_plays_makes_no_step() {
        let cases = [
            (60.0, 0, 1),
            (60.0, 1, 0),
            (1000.0, 0, 1),
            (120.0, 1, 0),
            (60.0, 0, 2),
            (120.0, 2, 1),
        ];
        for (hz, was, to) in cases {
            let [out, before, after] = changed(hz, was, to);
            let steps = |of: &[(f32, f32)]| {
                of[12_000..].windows(2).fold(0.0f32, |most, w| {
                    most.max((w[1].0 - w[0].0).abs())
                        .max((w[1].1 - w[0].1).abs())
                })
            };
            // No sample is further from the last than the sound's own
            // steps are, and a little for the crossing.
            let most = steps(&before).max(steps(&after));
            assert!(
                steps(&out) < most * 1.25,
                "{hz}: {} for {most}",
                steps(&out)
            );
            // Up to the change it is the one slope, and a tenth of a
            // second after it the other.
            assert_eq!(out[..24_000], before[..24_000]);
            let off = out[28_800..]
                .iter()
                .zip(&after[28_800..])
                .fold(0.0f32, |off, (a, b)| {
                    off.max((a.1 - b.1).abs()).max((a.0 - b.0).abs())
                });
            assert!(off < 1e-4, "{hz} to {to}: {off}");
        }
    }

    #[test]
    fn before_anything_has_played_the_slope_is_the_one_that_was_set() {
        // A song opened with the steeper slope has it from its first
        // sample, and after a jump it has nothing left of the other.
        let mut set = MidSide::new(48_000.0);
        set.guard(150.0, 1);
        let mut moved = MidSide::new(48_000.0);
        moved.guard(150.0, 0);
        (0..999).for_each(|i| {
            moved.weigh(0.0, (i as f32 * 0.1).sin(), 0.0, BOTH);
        });
        moved.reset();
        moved.guard(150.0, 1);
        for i in 0..4800 {
            let x = (i as f32 * 0.01).sin();
            assert_eq!(
                set.weigh(x, x, 0.0, BOTH),
                moved.weigh(x, x, 0.0, BOTH),
                "{i}"
            );
        }
    }

    // How strong a tone at `hz` is over both sides, and in the middle
    // and on the sides alone, in dB against what went in on both, with
    // the guard at 120 Hz: `(m, s)` is where it stands.
    fn made_up(halves: &mut MidSide, hz: f32, (m, s): (f32, f32)) -> [f64; 3] {
        let n = 96_000;
        let mut sums = [0.0f64; 3];
        for i in 0..n {
            let turn = std::f64::consts::TAU * (hz as f64 * i as f64 / 48_000.0).fract();
            let (mid, side) = (turn.sin() as f32 * m, turn.sin() as f32 * s);
            let (a, b) = halves.weigh(mid, side, 0.0, BOTH);
            if i >= n / 2 {
                sums[0] += (mid as f64).powi(2) + (side as f64).powi(2);
                sums[1] += (a as f64).powi(2);
                sums[2] += (b as f64).powi(2);
            }
        }
        let db = |x: f64| 10.0 * (x / sums[0]).max(1e-12).log10();
        [db(sums[1] + sums[2]), db(sums[1]), db(sums[2])]
    }

    fn guarded(slope: usize, amount: f32, alone: bool, straight: bool) -> MidSide {
        let mut halves = MidSide::new(48_000.0);
        if straight {
            halves.straighten(120.0, slope);
        }
        halves.make_up(amount, alone);
        halves.guard(120.0, slope);
        halves
    }

    #[test]
    fn made_up_the_bass_is_as_strong_as_it_was_wherever_it_stood() {
        // On the left alone, on the right alone, opposite on the two,
        // and leaning either way.
        let stands = [(0.3, 0.3), (0.3, -0.3), (0.0, 0.5), (0.4, 0.1), (0.1, -0.4)];
        for (slope, straight) in (0..3).flat_map(|s| [(s, false), (s, true)]) {
            for ((m, s), hz) in stands
                .into_iter()
                .flat_map(|at| [15.0, 30.0, 45.0, 120.0].map(|hz| (at, hz)))
            {
                let run = |amount: f32| {
                    let mut halves = guarded(slope, amount, false, straight);
                    made_up(&mut halves, hz, (m, s))
                };
                let (bare, [both, _, side]) = (run(0.0), run(1.0));
                // What is under the corner goes to the middle and what
                // is over it stays: the two are one, but their powers
                // are not quite, so round the corner itself there is a
                // dip, 3 dB at most where all of it was on the sides.
                let steep = [2, 4, 8][slope];
                let under = 1.0 / (1.0 + (hz as f64 / 120.0).powi(steep));
                let (m, s) = ((m as f64).powi(2), (s as f64).powi(2));
                let kept = under.powi(2) + (1.0 - under).powi(2);
                let want = 10.0 * ((m + s * kept) / (m + s)).log10();
                let said = format!("slope {slope}, straight {straight}, {m:.2} {s:.2} at {hz}");
                assert!((both - want).abs() < 0.25, "{said}: {both} for {want} dB");
                assert!(want > -3.02 && (hz > 30.0 || want > -0.6), "{said}: {want}");
                // It is in the middle: the sides are as they were.
                assert!((side - bare[2]).abs() < 0.3, "{said}: {side} for {bare:?}");
            }
        }
        // With none of it a bass that is opposite is gone, and with
        // twice as much it is twice as loud.
        let opposite = |amount| made_up(&mut guarded(1, amount, false, false), 45.0, (0.0, 0.5));
        assert!(opposite(0.0)[0] < -30.0);
        assert!((opposite(2.0)[1] - 6.02).abs() < 0.3);
        // Over the corner nothing is added.
        let over = made_up(&mut guarded(1, 1.0, false, false), 1000.0, (0.3, 0.3));
        assert!(over[0].abs() < 0.05, "{over:?}");
    }

    // The guard at 120 Hz taking `share` of what is under it.
    fn taking(slope: usize, share: f32, amount: f32, straight: bool) -> MidSide {
        let mut halves = MidSide::new(48_000.0);
        if straight {
            halves.straighten(120.0, slope);
        }
        halves.take(share);
        halves.make_up(amount, false);
        halves.guard(120.0, slope);
        halves
    }

    #[test]
    fn asked_to_take_some_of_it_the_guard_turns_the_bass_down_that_far_and_turns_nothing() {
        for (slope, straight) in (0..3).flat_map(|s| [(s, false), (s, true)]) {
            for (share, hz) in [0.25f32, 0.5, 0.75]
                .into_iter()
                .flat_map(|share| [30.0f32, 60.0, 120.0, 240.0, 2000.0].map(|hz| (share, hz)))
            {
                // The same tone on both halves, so that what is between
                // them is the guard's: where the sides stand against the
                // middle, as a level and a turn.
                let mut halves = taking(slope, share, 0.0, straight);
                let (mut with, mut square) = (0.0f64, 0.0f64);
                for i in 0..96_000 {
                    let turn = std::f64::consts::TAU * (hz as f64 * i as f64 / 48_000.0).fract();
                    let now = turn.sin() as f32 * 0.5;
                    let (mid, side) = halves.weigh(now, now, 0.0, BOTH);
                    if i >= 48_000 {
                        with += mid as f64 * side as f64;
                        square += (mid as f64).powi(2);
                    }
                }
                let level = with / square;
                let under = 1.0 / (1.0 + (hz as f64 / 120.0).powi([2, 4, 8][slope]));
                let want = 1.0 - share as f64 * under;
                let said = format!("{share} at {hz} Hz, slope {slope}, straight {straight}");
                assert!(
                    (level - want).abs() < 0.02,
                    "{said}: {level:.3} for {want:.3}"
                );
            }
        }
    }

    #[test]
    fn some_of_it_taken_and_made_up_the_bass_is_as_strong_as_it_was() {
        for (slope, share) in (0..3).flat_map(|s| [0.3f32, 0.6].map(|share| (s, share))) {
            for (m, s) in [(0.3, 0.3), (0.3, -0.3), (0.0, 0.5), (0.4, 0.1)] {
                let mut halves = taking(slope, share, 1.0, false);
                let [both, _, side] = made_up(&mut halves, 30.0, (m, s));
                assert!(
                    both.abs() < 0.6,
                    "{share}, slope {slope}, {m} {s}: {both} dB"
                );
                let own = 20.0 * (s.abs() as f64 / (m * m + s * s).sqrt() as f64).log10();
                let left = own + 20.0 * (1.0 - share as f64).log10();
                assert!((side - left).abs() < 0.8, "{share}: {side} for {left}");
            }
        }
    }

    #[test]
    fn all_of_it_taken_is_the_guard_as_it_was_and_none_of_it_leaves_every_level() {
        let mut all = taking(1, 1.0, 0.0, false);
        let mut plain = MidSide::new(48_000.0);
        plain.guard(120.0, 1);
        for i in 0..9600 {
            let (m, s) = ((i as f32 * 0.007).sin(), (i as f32 * 0.011).cos());
            assert_eq!(all.weigh(m, s, 0.0, BOTH), plain.weigh(m, s, 0.0, BOTH));
        }
        for hz in [20.0, 60.0, 120.0, 1000.0] {
            let [both, _, side] = made_up(&mut taking(1, 0.0, 1.0, false), hz, (0.3, 0.3));
            assert!(
                both.abs() < 0.02 && (side + 3.01).abs() < 0.02,
                "{hz}: {both} {side}"
            );
        }
    }

    #[test]
    fn how_much_is_taken_is_moved_without_a_step() {
        // A low note on the sides, and the share moved each way while it
        // plays: no sample is further from the last than the note and the
        // turn it is given can take it.
        let mut halves = taking(0, 1.0, 0.0, false);
        let (mut last, mut most) = (0.0f32, 0.0f32);
        for i in 0..144_000 {
            if i % 64 == 0 {
                halves.take(if (48_000..96_000).contains(&i) {
                    0.2
                } else {
                    1.0
                });
                halves.guard(120.0, 0);
            }
            let x = 0.5 * (std::f32::consts::TAU * 50.0 * i as f32 / 48_000.0).sin();
            let (_, side) = halves.weigh(0.0, x, 0.0, BOTH);
            if i > 24_000 {
                most = most.max((side - last).abs());
            }
            last = side;
        }
        let own = 0.5 * std::f32::consts::TAU * 50.0 / 48_000.0;
        assert!(
            most < own * 1.2,
            "{most} for a note that goes {own} a sample"
        );
    }

    #[test]
    fn the_guard_goes_as_high_as_it_is_asked_to_and_turns_nothing() {
        for (corner, slope) in [600.0f32, 2000.0, 8000.0]
            .into_iter()
            .flat_map(|hz| [(hz, 0), (hz, 1), (hz, 2)])
        {
            let ((mid, mid_turn), (side, side_turn)) = through_guard(corner, slope, corner);
            assert!(
                (side + 6.02).abs() < 0.1,
                "{corner}, slope {slope}: {side} dB"
            );
            assert!(
                mid.abs() < 0.01,
                "{corner}, slope {slope}: the middle is {mid} dB"
            );
            let apart = (mid_turn - side_turn + 540.0).rem_euclid(360.0) - 180.0;
            assert!(
                apart.abs() < 0.5,
                "{corner}, slope {slope}: {apart} degrees apart"
            );
        }
        // In a render at its best the same is taken, to half a dB up to
        // a corner of 2 kHz.
        for (corner, slope) in [600.0f32, 2000.0]
            .into_iter()
            .flat_map(|hz| [(hz, 0), (hz, 1), (hz, 2)])
        {
            let mut playing = MidSide::new(48_000.0);
            playing.guard(corner, slope);
            let mut render = MidSide::new(48_000.0);
            render.straighten(corner, slope);
            render.guard(corner, slope);
            for times in [0.5, 1.0, 2.0] {
                let (played, _) = through(&mut playing, corner * times);
                let (straight, _) = through(&mut render, corner * times);
                let off = 20.0 * ((straight + 0.003) / (played + 0.003)).log10();
                assert!(
                    off.abs() < 0.5,
                    "{corner} by {times}, slope {slope}: {off} dB"
                );
            }
        }
    }

    #[test]
    fn made_up_none_of_it_leaves_the_very_samples() {
        let mut with = guarded(1, 0.0, false, false);
        let mut without = MidSide::new(48_000.0);
        without.guard(120.0, 1);
        for i in 0..9600 {
            let (m, s) = ((i as f32 * 0.007).sin(), (i as f32 * 0.011).cos());
            assert_eq!(with.weigh(m, s, 0.0, BOTH), without.weigh(m, s, 0.0, BOTH));
        }
        // And with no guard there is nothing taken to make up.
        with.make_up(1.0, true);
        with.guard(0.0, 1);
        assert_eq!(with.weigh(0.25, -0.5, 0.0, BOTH), (0.25, -0.5));
    }

    #[test]
    fn what_the_guard_takes_can_be_heard_by_itself() {
        for (slope, straight) in (0..3).flat_map(|s| [(s, false), (s, true)]) {
            let said = format!("slope {slope}, straight {straight}");
            // Bass on the sides is there whole, and nothing of the
            // middle is; at the top there is nothing at all.
            let low = made_up(&mut guarded(slope, 0.0, true, straight), 20.0, (0.0, 0.5));
            assert!(low[2].abs() < 0.6, "{said}: {low:?}");
            let mid = made_up(&mut guarded(slope, 1.0, true, straight), 30.0, (0.5, 0.0));
            assert!(mid[0] < -80.0, "{said}: {mid:?}");
            let top = made_up(&mut guarded(slope, 0.0, true, straight), 2000.0, (0.5, 0.5));
            assert!(top[0] < -40.0, "{said}: {top:?}");
        }
    }

    #[test]
    fn making_up_and_hearing_what_is_taken_come_and_go_without_a_step() {
        // A bass and a tone over it, with each asked for half way in
        // and let go again.
        for (amount, alone) in [(1.0, false), (0.0, true), (2.0, true)] {
            let mut halves = guarded(1, 0.0, false, false);
            let mut last = (0.0f32, 0.0f32);
            let mut most = [0.0f32; 2];
            for i in 0..96_000 {
                if i % 64 == 0 {
                    let on = (24_000..60_000).contains(&i);
                    halves.make_up(if on { amount } else { 0.0 }, on && alone);
                    halves.guard(120.0, 1);
                }
                let turn =
                    |hz: f64| (std::f64::consts::TAU * (hz * i as f64 / 48_000.0).fract()).sin();
                let x = (turn(60.0) * 0.4 + turn(500.0) * 0.1) as f32;
                let out = halves.weigh(x, x, 0.0, BOTH);
                let step = (out.0 - last.0).abs().max((out.1 - last.1).abs());
                last = out;
                if i > 12_000 {
                    let which = (i >= 24_000) as usize;
                    most[which] = most[which].max(step);
                }
            }
            // Twice the bass is steeper by what it adds.
            let room = 1.3 + amount * 0.5;
            assert!(most[1] < most[0] * room, "{amount} {alone}: {most:?}");
        }
    }

    #[test]
    #[ignore = "prints what the guard costs"]
    fn what_the_guard_costs() {
        for (slope, amount) in (0..3).flat_map(|s| [(s, 0.0), (s, 1.0)]) {
            let mut halves = guarded(slope, amount, false, false);
            let n = 4_800_000;
            let start = std::time::Instant::now();
            let sum = (0..n).fold(0.0f32, |sum, i| {
                let x = std::hint::black_box((i % 97) as f32 * 0.01 - 0.5);
                let (m, s) = halves.weigh(x, x * 0.5, 0.0, BOTH);
                sum + m + s
            });
            std::hint::black_box(sum);
            let part = start.elapsed().as_secs_f64() / (n as f64 / 48_000.0);
            println!(
                "slope {slope}, makeup {amount}: {:.3}% of a core",
                part * 100.0
            );
        }
    }

    #[test]
    #[ignore = "prints how near the straight guard is to the played one"]
    fn how_near_the_straight_guard_is() {
        for slope in 0..3 {
            for corner in [10.0f32, 20.0, 30.0, 40.0, 60.0] {
                let mut line = format!("slope {slope}, {corner} Hz:");
                for times in [0.5, 1.0, 2.0, 4.0] {
                    let mut playing = MidSide::new(48_000.0);
                    playing.guard(corner, slope);
                    let mut render = MidSide::new(48_000.0);
                    render.straighten(corner, slope);
                    let db = |of: &mut MidSide| 20.0 * through(of, corner * times).0.log10();
                    line += &format!(" {:.2}/{:.2}", db(&mut render), db(&mut playing));
                }
                println!("{line}");
            }
        }
    }
}
