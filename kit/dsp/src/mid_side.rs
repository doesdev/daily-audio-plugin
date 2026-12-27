//! The middle and the sides: taking a left and a right apart into
//! them and putting them back, hearing and weighing either, and
//! filtering one without smearing the picture. `docs/mid-side.md` is
//! why each of these is the way it is; every plugin that works on the
//! two apart uses these and nothing of its own.

use crate::{Bands, LATENCIES_MS, Smooth};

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

/// The same guard falling twice as fast, 24 dB an octave: the sides go
/// through two second order stages, which is the Linkwitz-Riley of the
/// next order up, and the middle gets the turn of phase those two add
/// up to, again with all of its level. Heard against `SideCut`, more of
/// the sides is left over the corner and less of them under it, and the
/// pair is turned twice as far, the two halves still alike.
///
/// Its memory is in doubles: a corner this low under a high rate is
/// where singles hiss (`docs/quality.md`, "Doubles").
#[derive(Debug, Clone, Copy)]
struct SteepCut {
    rate: f32,
    go: [f64; 3],
    side: [[f64; 2]; 2],
    mid: [f64; 2],
}

// How damped each stage is: what is flat up to its corner.
const DAMPED: f64 = std::f64::consts::SQRT_2;

impl SteepCut {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            go: [0.0; 3],
            side: [[0.0; 2]; 2],
            mid: [0.0; 2],
        }
    }

    fn set(&mut self, hz: f32) {
        let hz = (hz as f64).clamp(0.0, self.rate as f64 * 0.45);
        let g = (std::f64::consts::PI * hz / self.rate as f64).tan();
        let first = 1.0 / (1.0 + g * (g + DAMPED));
        self.go = [first, g * first, g * g * first];
    }

    fn reset(&mut self) {
        (self.side, self.mid) = ([[0.0; 2]; 2], [0.0; 2]);
    }

    #[inline]
    fn next(&mut self, mid: f32, side: f32) -> (f32, f32) {
        let go = self.go;
        // What is round the corner and what is under it, by one stage.
        let stage = |x: f64, kept: &mut [f64; 2]| {
            let push = x - kept[1];
            let round = go[0] * kept[0] + go[1] * push;
            let under = kept[1] + go[1] * kept[0] + go[2] * push;
            *kept = [2.0 * round - kept[0], 2.0 * under - kept[1]];
            (round, under)
        };
        let over = self.side.iter_mut().fold(side as f64, |x, kept| {
            let (round, under) = stage(x, kept);
            x - DAMPED * round - under
        });
        let (round, _) = stage(mid as f64, &mut self.mid);
        let turned = mid as f64 - 2.0 * DAMPED * round;
        (turned as f32, over as f32)
    }
}

// How long one slope takes to give way to the other, in seconds, once
// the one coming in has heard enough to be right.
const CROSS: f32 = 0.02;
// How long that is, in turns of the corner: a stage forgets that it
// started from nothing in about one, to under a thousandth.
const WARM_TURNS: f32 = 1.2;

/// The guard as it plays, at either slope. While the slope changes both
/// run, and one is faded to the other; at any other time only one does.
#[derive(Debug, Clone, Copy)]
struct Guard {
    rate: f32,
    hz: f32,
    gentle: SideCut,
    steep: SteepCut,
    is_steep: bool,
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
            is_steep: false,
            left: 0,
            cross: (rate * CROSS).max(1.0) as u32,
            begun: false,
        }
    }

    fn reset(&mut self) {
        self.gentle.reset();
        self.steep.reset();
        (self.left, self.begun) = (0, false);
    }

    fn set(&mut self, hz: f32, steep: bool) {
        if hz <= 0.0 {
            self.reset();
        }
        self.hz = hz;
        self.gentle.set(hz);
        self.steep.set(hz);
        // A change asked for in the middle of one waits for its end:
        // this is called again before then.
        if steep == self.is_steep || self.left > 0 {
            return;
        }
        self.is_steep = steep;
        match steep {
            true => self.steep.reset(),
            false => self.gentle.reset(),
        }
        if self.begun {
            self.left = (self.rate * WARM_TURNS / hz) as u32 + self.cross;
        }
    }

    #[inline]
    fn next(&mut self, mid: f32, side: f32) -> (f32, f32) {
        if self.hz <= 0.0 {
            return (mid, side);
        }
        self.begun = true;
        if self.left == 0 {
            return match self.is_steep {
                true => self.steep.next(mid, side),
                false => self.gentle.next(mid, side),
            };
        }
        let (gentle, steep) = (self.gentle.next(mid, side), self.steep.next(mid, side));
        let (from, to) = match self.is_steep {
            true => (gentle, steep),
            false => (steep, gentle),
        };
        let old = (self.left as f32 / self.cross as f32).min(1.0);
        self.left -= 1;
        (to.0 + (from.0 - to.0) * old, to.1 + (from.1 - to.1) * old)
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
// is what the guard takes from the sides: `fc^2 / (f^2 + fc^2)` by the
// two one-pole stages of `SideCut`, whose shape in time is a decay
// either way, and `fc^4 / (f^4 + fc^4)` by the two of `SteepCut`, whose
// shape is a decay that turns as it goes. The taps kept add up to one,
// so the lowest note is taken whole however much of the decay there was
// room for. Nought is none.
fn under(hz: f32, steep: bool, rate: f32, half: usize) -> impl Fn(usize) -> f64 {
    let fall = std::f64::consts::TAU * hz as f64 / rate as f64;
    let (fall, turn) = match steep {
        true => (fall / DAMPED, fall / DAMPED),
        false => (fall, 0.0),
    };
    let tap = move |n: usize| {
        let (sin, cos) = (turn * n as f64).sin_cos();
        (-fall * n as f64).exp() * (cos + sin)
    };
    let kept = 1.0 + 2.0 * (1..=half).map(tap).sum::<f64>();
    let scale = if hz > 0.0 { 1.0 / kept } else { 0.0 };
    move |n| scale * tap(n)
}

/// The same, eased so a solo or a move of the balance does not click.
pub struct MidSide {
    mid: Smooth,
    side: Smooth,
    cut: Guard,
    // For a render at any cost: the guard with no turn of phase, the
    // corner and the slope it was last given, and the rate.
    straight: Option<(Bands, (f32, bool))>,
    rate: f32,
}

impl MidSide {
    pub fn new(rate: f32) -> Self {
        Self {
            mid: Smooth::new(1.0, 20.0, rate),
            side: Smooth::new(1.0, 20.0, rate),
            cut: Guard::new(rate),
            straight: None,
            rate,
        }
    }

    /// For a render at any cost (`docs/quality.md`): the guard for
    /// bass on the sides done with no turn of phase at all. The sides
    /// lose exactly what the guard takes from them when playing, and the middle is
    /// not turned to match, because there is no turn to match: it only
    /// waits. That costs latency, which `delay` then says, so this is
    /// for `prepare`, with the two settings as they stand; a corner of nought
    /// leaves the guard as it is when playing. Allocates.
    pub fn straighten(&mut self, hz: f32, steep: bool) {
        self.straight = (hz > 0.0).then(|| {
            // What is under the corner, as a filter with no turn of
            // phase, is a decay either side of the middle. Five of its
            // time constants are all but all of it. The steeper one's
            // are longer by the root of two, and seven are kept: it is
            // held to what it takes twice as far down.
            let kept = if steep { 7.0 * DAMPED as f32 } else { 5.0 };
            let reach_ms = kept * 1000.0 / (std::f32::consts::TAU * hz);
            let ms = LATENCIES_MS
                .into_iter()
                .find(|ms| *ms as f32 >= reach_ms)
                .unwrap_or(LATENCIES_MS[LATENCIES_MS.len() - 1]);
            let half = (ms as f32 * 0.001 * self.rate).round() as usize;
            let taken = under(hz, steep, self.rate, half);
            (Bands::shaped(self.rate, ms, taken), (hz, steep))
        });
    }

    /// How late `weigh` is, in samples: nought unless straightened.
    pub fn delay(&self) -> usize {
        self.straight.as_ref().map_or(0, |(bands, _)| bands.delay())
    }

    /// Where the guard for bass on the sides sits (`kit::sides_from`)
    /// and how fast it falls (`kit::sides_slope`): below `hz` the sides
    /// are taken away, at 12 dB an octave or, `steep`, at 24. Nought is
    /// no guard, and then `weigh` leaves the very samples. Once a
    /// block: it is a corner that is set and left. The slope can be
    /// changed while it plays: one is faded to the other.
    pub fn guard(&mut self, hz: f32, steep: bool) {
        if let Some((bands, was)) = &mut self.straight {
            // Moved while rendering, the straight guard follows, as
            // late as it was made: at nought it passes everything.
            bands.shape_on();
            let now = (hz, steep);
            if now != *was && bands.reshape(under(hz, steep, self.rate, bands.delay())) {
                *was = now;
            }
            return;
        }
        self.cut.set(hz, steep);
    }

    /// Forgets the sound the guard has heard.
    pub fn reset(&mut self) {
        self.cut.reset();
        if let Some((bands, _)) = &mut self.straight {
            bands.reset();
        }
    }

    /// The last thing done to the two halves: the guard, then the
    /// balance and the solo.
    #[inline]
    pub fn weigh(&mut self, mid: f32, side: f32, balance: f32, listen: usize) -> (f32, f32) {
        let (mid, side) = match &mut self.straight {
            // What is under the corner is taken from the sides, and
            // the middle waits as long.
            Some((bands, _)) => (bands.wait(0, mid), bands.next(0, side, 0.0)),
            None => self.cut.next(mid, side),
        };
        let (mid_gain, side_gain) = self.next(balance, listen);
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
        halves.guard(200.0, false);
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
        halves.guard(0.0, false);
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
        for (corner, steep) in [60.0f32, 120.0, 250.0]
            .into_iter()
            .flat_map(|hz| [(hz, false), (hz, true)])
        {
            let mut playing = MidSide::new(48_000.0);
            playing.guard(corner, steep);
            let mut render = MidSide::new(48_000.0);
            render.straighten(corner, steep);
            render.guard(corner, steep);
            assert!(render.delay() > 0);
            for hz in [corner / 2.0, corner, corner * 2.0, 3000.0] {
                let (as_played, _) = through(&mut playing, hz);
                let (straight, off) = through(&mut render, hz);
                // The same level from the sides, to a third of a dB.
                assert!(
                    (straight / as_played - 1.0).abs() < 0.04,
                    "steep {steep}, {corner} Hz corner, {hz} Hz: {straight} for {as_played}"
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
        render.straighten(120.0, false);
        render.guard(120.0, false);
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
        none.straighten(0.0, false);
        assert_eq!(none.delay(), 0);
    }

    #[test]
    fn a_straight_guard_moved_while_it_renders_follows_as_late_as_it_was() {
        let mut render = MidSide::new(48_000.0);
        render.straighten(120.0, false);
        let late = render.delay();
        // Taken off: after the crossing the sides pass whole, as late.
        for _ in 0..200 {
            render.guard(0.0, false);
            (0..64).for_each(|_| {
                render.weigh(0.0, 0.5, 0.0, BOTH);
            });
        }
        assert_eq!(render.delay(), late);
        assert_eq!(render.weigh(0.0, 0.5, 0.0, BOTH).1, 0.5);
    }

    // How the middle and the sides each come through the guard at
    // `corner`, as (level, phase in degrees), at a tone of `hz`.
    fn through_guard(corner: f32, steep: bool, hz: f32) -> ((f64, f64), (f64, f64)) {
        let rate = 48_000.0;
        let mut halves = MidSide::new(rate);
        halves.guard(corner, steep);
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
    fn the_steeper_guard_falls_24_db_an_octave_and_the_picture_does_not_turn() {
        for corner in [60.0f32, 120.0, 300.0] {
            // Down at the corner, an octave under it, two under it,
            // and an octave over: what a Linkwitz-Riley of the fourth
            // order is, to a tenth of a dB.
            let cases = [(1.0, -6.02), (0.5, -24.61), (0.25, -48.2), (2.0, -0.53)];
            for (times, want) in cases {
                let hz = corner * times;
                let ((mid, mid_turn), (side, side_turn)) = through_guard(corner, true, hz);
                assert!((side - want).abs() < 0.1, "{corner} at {hz}: {side} dB");
                assert!(mid.abs() < 0.01, "{corner} at {hz}: the middle is {mid} dB");
                let apart = (mid_turn - side_turn + 540.0).rem_euclid(360.0) - 180.0;
                assert!(apart.abs() < 0.5, "{corner} at {hz}: {apart} degrees apart");
            }
            // The one that was there falls half as fast.
            let (_, (gentle, _)) = through_guard(corner, false, corner * 0.25);
            assert!((gentle + 24.6).abs() < 0.1, "{corner}: {gentle} dB");
        }
    }

    // What comes out with the slope changed at sample 24,000 of a tone
    // on both halves, and what the two slopes give when left alone.
    fn changed(hz: f32, to: bool) -> [Vec<(f32, f32)>; 3] {
        let run = |slope: &dyn Fn(usize) -> bool| {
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
        [run(&|i| (i >= 24_000) == to), run(&|_| !to), run(&|_| to)]
    }

    #[test]
    fn changing_the_slope_while_it_plays_makes_no_step() {
        for (hz, to) in [(60.0, true), (60.0, false), (1000.0, true), (120.0, false)] {
            let [out, before, after] = changed(hz, to);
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
        set.guard(150.0, true);
        let mut moved = MidSide::new(48_000.0);
        moved.guard(150.0, false);
        (0..999).for_each(|i| {
            moved.weigh(0.0, (i as f32 * 0.1).sin(), 0.0, BOTH);
        });
        moved.reset();
        moved.guard(150.0, true);
        for i in 0..4800 {
            let x = (i as f32 * 0.01).sin();
            assert_eq!(
                set.weigh(x, x, 0.0, BOTH),
                moved.weigh(x, x, 0.0, BOTH),
                "{i}"
            );
        }
    }

    #[test]
    #[ignore = "prints how near the straight guard is to the played one"]
    fn how_near_the_straight_guard_is() {
        for steep in [false, true] {
            for corner in [10.0f32, 20.0, 30.0, 40.0, 60.0] {
                let mut line = format!("steep {steep}, {corner} Hz:");
                for times in [0.5, 1.0, 2.0, 4.0] {
                    let mut playing = MidSide::new(48_000.0);
                    playing.guard(corner, steep);
                    let mut render = MidSide::new(48_000.0);
                    render.straighten(corner, steep);
                    let db = |of: &mut MidSide| 20.0 * through(of, corner * times).0.log10();
                    line += &format!(" {:.2}/{:.2}", db(&mut render), db(&mut playing));
                }
                println!("{line}");
            }
        }
    }
}
