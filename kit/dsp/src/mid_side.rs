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
// is what the two one-pole stages of `SideCut` take from the sides,
// `fc^2 / (f^2 + fc^2)`, whose shape in time is a decay either way.
// The taps kept add up to one, so the lowest note is taken whole
// however much of the decay there was room for. Nought is none.
fn under(hz: f32, rate: f32, half: usize) -> impl Fn(usize) -> f64 {
    let fall = std::f64::consts::TAU * hz as f64 / rate as f64;
    let r = (-fall).exp();
    let kept = 1.0 + 2.0 * r * (1.0 - r.powi(half as i32)) / (1.0 - r).max(1e-12);
    let scale = if hz > 0.0 { 1.0 / kept } else { 0.0 };
    move |n| scale * (-fall * n as f64).exp()
}

/// The same, eased so a solo or a move of the balance does not click.
pub struct MidSide {
    mid: Smooth,
    side: Smooth,
    cut: SideCut,
    // For a render at any cost: the guard with no turn of phase, the
    // corner it was last given, and the rate.
    straight: Option<(Bands, f32)>,
    rate: f32,
}

impl MidSide {
    pub fn new(rate: f32) -> Self {
        Self {
            mid: Smooth::new(1.0, 20.0, rate),
            side: Smooth::new(1.0, 20.0, rate),
            cut: SideCut::new(rate),
            straight: None,
            rate,
        }
    }

    /// For a render at any cost (`docs/quality.md`): the guard for
    /// bass on the sides done with no turn of phase at all. The sides
    /// lose exactly what `SideCut` takes from them, and the middle is
    /// not turned to match, because there is no turn to match: it only
    /// waits. That costs latency, which `delay` then says, so this is
    /// for `prepare`, with the corner as it stands; a corner of nought
    /// leaves the guard as it is when playing. Allocates.
    pub fn straighten(&mut self, hz: f32) {
        self.straight = (hz > 0.0).then(|| {
            // What the two stages of `SideCut` pass is, as a filter
            // with no turn of phase, a decay either side of the
            // middle. Five of its time constants are all but all of it.
            let reach_ms = 5.0 * 1000.0 / (std::f32::consts::TAU * hz);
            let ms = LATENCIES_MS
                .into_iter()
                .find(|ms| *ms as f32 >= reach_ms)
                .unwrap_or(LATENCIES_MS[LATENCIES_MS.len() - 1]);
            let half = (ms as f32 * 0.001 * self.rate).round() as usize;
            (Bands::shaped(self.rate, ms, under(hz, self.rate, half)), hz)
        });
    }

    /// How late `weigh` is, in samples: nought unless straightened.
    pub fn delay(&self) -> usize {
        self.straight.as_ref().map_or(0, |(bands, _)| bands.delay())
    }

    /// Where the guard for bass on the sides sits (`kit::sides_from`):
    /// below `hz` the sides are taken away. Nought is no guard, and
    /// then `weigh` leaves the very samples. Once a block: it is a
    /// corner that is set and left.
    pub fn guard(&mut self, hz: f32) {
        if let Some((bands, was)) = &mut self.straight {
            // Moved while rendering, the straight guard follows, as
            // late as it was made: at nought it passes everything.
            bands.shape_on();
            if hz != *was && bands.reshape(under(hz, self.rate, bands.delay())) {
                *was = hz;
            }
            return;
        }
        if hz <= 0.0 {
            self.cut.reset();
        }
        self.cut.set(hz);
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
        halves.guard(200.0);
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
        halves.guard(0.0);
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
        for corner in [60.0f32, 120.0, 250.0] {
            let mut playing = MidSide::new(48_000.0);
            playing.guard(corner);
            let mut render = MidSide::new(48_000.0);
            render.straighten(corner);
            render.guard(corner);
            assert!(render.delay() > 0);
            for hz in [corner / 2.0, corner, corner * 2.0, 3000.0] {
                let (as_played, _) = through(&mut playing, hz);
                let (straight, off) = through(&mut render, hz);
                // The same level from the sides, to a third of a dB.
                assert!(
                    (straight / as_played - 1.0).abs() < 0.04,
                    "{corner} Hz corner, {hz} Hz: {straight} for {as_played}"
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
        render.straighten(120.0);
        render.guard(120.0);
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
        none.straighten(0.0);
        assert_eq!(none.delay(), 0);
    }

    #[test]
    fn a_straight_guard_moved_while_it_renders_follows_as_late_as_it_was() {
        let mut render = MidSide::new(48_000.0);
        render.straighten(120.0);
        let late = render.delay();
        // Taken off: after the crossing the sides pass whole, as late.
        for _ in 0..200 {
            render.guard(0.0);
            (0..64).for_each(|_| {
                render.weigh(0.0, 0.5, 0.0, BOTH);
            });
        }
        assert_eq!(render.delay(), late);
        assert_eq!(render.weigh(0.0, 0.5, 0.0, BOTH).1, 0.5);
    }
}
