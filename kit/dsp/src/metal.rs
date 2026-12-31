//! What a coil is wound on, as a thing that remembers. `Inductor`'s
//! core has one play in it: the magnetisation stands still until the
//! flux has moved so far, and then follows. A real core is a great many
//! small regions, each of which lets go at its own moment, so it has no
//! level under which it loses nothing, its loop is round and not a
//! parallelogram, a small swing inside a large one makes a small loop of
//! its own, and when a loud sound stops, some of them stay where they
//! were left: the core is still magnetised, and the next quiet sound
//! finds it off its middle.
//!
//! Here it is twelve plays side by side, each a clamp (Prandtl and
//! Ishlinskii's model, which is Preisach's with the regions in a row).
//! Their sizes are spread so that at small swings the core obeys
//! Rayleigh's law, the one every core does: what a swing loses goes as
//! its cube, and what it adds is a third harmonic in step with that
//! loss. Being plays, none can give back more than it was given, so
//! nothing built on it can run away.
//!
//! Everything is counted in shares: a flux of one is a core as full as
//! its metal goes, and a current of one is what would take it there if
//! it stayed as easy to magnetise as it is at rest.

/// How many plays a core is.
pub const PLAYS: usize = 12;
// How much larger each is than the one before: twelve of them reach
// from the largest down to an eightieth of it.
const EACH: f64 = 1.5;

/// What a core is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metal {
    /// How many times harder than at rest it is to magnetise once it is
    /// full: its permeability, since full it is no better than air.
    pub full: f64,
    /// How full it is when half of that has come, and how sharply it
    /// comes: twice this is the power it rises by.
    pub knee: f64,
    pub sharp: i32,
    /// How much easier it gets to magnetise as its regions let go, as a
    /// share, and the flux by which the last of them has. The two say
    /// what it loses: nothing if either is nought.
    pub gives: f64,
    pub within: f64,
    /// How much flux there is in it when full, in tesla.
    pub tesla: f64,
}

/// Permalloy ground to dust and pressed into a ring, 125 times as easy
/// to magnetise as air: what the clean coils of the fifties were wound
/// on. The gaps between its grains let it fill very slowly. Its curve
/// is fitted to its maker's own, to four in a hundred down to half and
/// ten to a third; what it loses is Legg's figure for it (1.6 millionths
/// a gauss) and what holds it on is 0.3 oersted, both as published. How
/// much easier it gets at a middle swing is not: made to fit the other
/// two it is several times what the maker draws, and no one figure fits
/// all three.
pub const DUST: Metal = Metal {
    full: 125.0,
    knee: 3.7,
    sharp: 2,
    gives: 0.106,
    within: 0.0943,
    tesla: 0.75,
};

/// Four parts nickel to one of iron, rolled thin and stacked, with a
/// gap that leaves it a thousand times easier than air. Nearly nothing
/// holds it on, and it is straight until it is all but full, which is
/// soon. From published figures for the metal (20,000 at rest and
/// 100,000 at most, 0.03 oersted); the gap and how sharply it fills are
/// chosen.
pub const NICKEL: Metal = Metal {
    full: 1000.0,
    knee: 1.0,
    sharp: 8,
    gives: 0.04,
    within: 0.2,
    tesla: 0.75,
};

/// Silicon steel, stacked, with a gap that leaves it 500 times easier
/// than air. It holds the most, and at every level it drags: small
/// swings lose the largest share of any of the three. From published
/// figures for the metal (1,000 at rest and 8,000 at most, 0.41
/// oersted); the gap and how sharply it fills are chosen.
pub const STEEL: Metal = Metal {
    full: 500.0,
    knee: 1.0,
    sharp: 5,
    gives: 0.4375,
    within: 0.047,
    tesla: 2.0,
};

// `x` to a small whole power.
#[inline(always)]
fn raised(mut x: f64, mut by: i32) -> f64 {
    let mut all = 1.0;
    while by > 0 {
        if by & 1 == 1 {
            all *= x;
        }
        x *= x;
        by >>= 1;
    }
    all
}

impl Metal {
    /// How much a core of so many cubic metres holds before it is full,
    /// in joules, as `Core` counts it.
    pub fn holds(&self, cubic_metres: f64) -> f64 {
        const AIR: f64 = 4e-7 * std::f64::consts::PI;
        self.tesla * self.tesla * cubic_metres / (AIR * self.full)
    }

    // How far off nought, and how far round from the line, the push is
    // at which the flux turns back on itself: what a swing comes near
    // to as its harmonics stop falling off.
    fn turns(&self) -> (f64, f64) {
        let by = 2.0 * self.sharp as f64;
        let most = ((self.full - 1.0) * (by + 1.0)).max(1e-9);
        let flux = self.knee * most.powf(-1.0 / by);
        (flux * by / (by + 1.0), std::f64::consts::PI / by)
    }

    /// How far up a `tanh` would be driven for its harmonics to fall as
    /// slowly as this core's do with a swing to `flux`: what the kit's
    /// oversampler works a rate out from.
    pub fn reach(&self, flux: f64) -> f32 {
        let (far, round) = self.turns();
        let up = (flux + self.crowds(flux).0).abs() / far;
        if up < 0.2 {
            return 0.0;
        }
        let (across, off) = (round.cos() / up, round.sin() / up);
        let wide = 0.5 * ((across - 1.0).hypot(off) + (across + 1.0).hypot(off));
        let over = (wide * wide - 1.0).max(1e-9).sqrt();
        (std::f64::consts::PI / (2.0 * over)) as f32
    }

    /// The share of a swing's push that is lost and not given back, for
    /// a swing to `flux` either way that lets go of only some of the
    /// regions: the tangent of the angle it lags by. Rayleigh's law.
    pub fn loss(&self, flux: f64) -> f64 {
        let each = self.gives / self.within.max(1e-9);
        2.0 / (3.0 * std::f64::consts::PI) * each * flux
    }

    /// What it takes to bring a full core back to nothing, as a current:
    /// what is left holding it when every region has let go.
    pub fn holds_on(&self) -> f64 {
        0.5 * self.gives * self.within
    }

    // What it takes over and above what an empty core would, with
    // nothing in it that remembers, and how fast that rises.
    #[inline]
    fn crowds(&self, flux: f64) -> (f64, f64) {
        let u = flux / self.knee;
        let up = raised(u * u, self.sharp);
        let over = 1.0 / (1.0 + up);
        let share = up * over;
        let most = self.full - 1.0;
        (
            most * flux * share,
            most * (share + 2.0 * self.sharp as f64 * share * over),
        )
    }
}

// Where a region that stood at `was` stands when it may be from `low`
// to `high`. Plain comparisons, which are one instruction each, where
// `max` and `min` stop to ask whether either is a number.
#[inline(always)]
fn dragged(was: f64, low: f64, high: f64) -> f64 {
    let at = if was < low { low } else { was };
    if at > high { high } else { at }
}

/// One core: how its regions stand. Made for a `Metal`, which is given
/// to it each time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Magnet {
    // How far each may move before it lets go, how much each gives, and
    // where each was dragged to.
    plays: [f64; PLAYS],
    gives: [f64; PLAYS],
    at: [f64; PLAYS],
}

impl Default for Magnet {
    fn default() -> Self {
        Self {
            plays: [0.0; PLAYS],
            gives: [0.0; PLAYS],
            at: [0.0; PLAYS],
        }
    }
}

impl Magnet {
    pub fn new(metal: &Metal) -> Self {
        let mut new = Self::default();
        new.cast(metal);
        new
    }

    /// Makes it of `metal`, and keeps how it stands.
    pub fn cast(&mut self, metal: &Metal) {
        // Regions spread evenly over how far they may move, gathered
        // into twelve sorts, each of which stands for those from the last
        // sort's edge to its own. It lets go in the middle of them.
        let mut edge = 0.0;
        for n in 0..PLAYS {
            let to = metal.within * EACH.powi(n as i32 + 1 - PLAYS as i32);
            self.plays[n] = 0.5 * (edge + to);
            self.gives[n] = metal.gives * (to - edge) / metal.within.max(1e-12);
            edge = to;
        }
    }

    pub fn reset(&mut self) {
        self.at = [0.0; PLAYS];
    }

    /// The current it takes to hold `flux`, over what an empty core of
    /// no memory would take, and how fast that rises with the flux.
    /// Nothing is kept: ask as often as it takes to find the flux.
    #[inline]
    pub fn takes(&self, metal: &Metal, flux: f64) -> (f64, f64) {
        let (more, slope) = metal.crowds(flux);
        // Four sums side by side, which is how a processor likes them.
        let (mut held, mut loose) = ([0.0f64; 4], [0.0f64; 4]);
        for n in (0..PLAYS).step_by(4) {
            for lane in 0..4 {
                let (was, play) = (self.at[n + lane], self.plays[n + lane]);
                let gives = self.gives[n + lane];
                let at = dragged(was, flux - play, flux + play);
                held[lane] += gives * at;
                loose[lane] += if at != was { gives } else { 0.0 };
            }
        }
        (
            more - (held[0] + held[1] + held[2] + held[3]),
            slope - (loose[0] + loose[1] + loose[2] + loose[3]),
        )
    }

    /// The flux has gone to `flux`. Gives back the current that takes,
    /// as `takes` does, and how much the regions that let go on the way
    /// weigh, each squared: the corners this put in the current, for a
    /// step of one.
    #[inline]
    pub fn goes(&mut self, metal: &Metal, flux: f64) -> (f64, f64) {
        let (more, _) = metal.crowds(flux);
        let (mut held, mut corners) = ([0.0f64; 4], [0.0f64; 4]);
        for n in (0..PLAYS).step_by(4) {
            for lane in 0..4 {
                let (was, play) = (self.at[n + lane], self.plays[n + lane]);
                let gives = self.gives[n + lane];
                let at = dragged(was, flux - play, flux + play);
                self.at[n + lane] = at;
                held[lane] += gives * at;
                corners[lane] += if at != was { gives * gives } else { 0.0 };
            }
        }
        (
            more - (held[0] + held[1] + held[2] + held[3]),
            corners[0] + corners[1] + corners[2] + corners[3],
        )
    }

    /// The flux it would stay at with no current in it: what the sound
    /// has left behind in it.
    pub fn left(&self, metal: &Metal) -> f64 {
        let mut flux = 0.0;
        for _ in 0..24 {
            let (more, slope) = self.takes(metal, flux);
            let by = (flux + more) / (1.0 + slope).max(1e-6);
            flux -= by;
            if by.abs() < 1e-12 {
                break;
            }
        }
        flux
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const PLAIN: Metal = Metal {
        full: 125.0,
        knee: 0.9,
        sharp: 4,
        gives: 0.3,
        within: 0.3,
        tesla: 1.0,
    };

    // The current a sine of flux asks for, once it has gone round three
    // times.
    fn round(metal: &Metal, magnet: &mut Magnet, size: f64, n: usize) -> Vec<f64> {
        let mut out = Vec::new();
        for i in 0..4 * n {
            let flux = size * (TAU * i as f64 / n as f64).sin();
            let took = flux + magnet.takes(metal, flux).0;
            magnet.goes(metal, flux);
            if i >= 3 * n {
                out.push(took);
            }
        }
        out
    }

    // How much of `cycle` is a sine and a cosine at harmonic `h`.
    fn parts(cycle: &[f64], h: usize) -> [f64; 2] {
        let n = cycle.len() as f64;
        let mut sums = [0.0; 2];
        for (i, y) in cycle.iter().enumerate() {
            let at = TAU * (h * i) as f64 / n;
            sums[0] += 2.0 / n * y * at.sin();
            sums[1] += 2.0 / n * y * at.cos();
        }
        sums
    }

    #[test]
    fn a_small_swing_loses_by_rayleighs_law() {
        // The share lost goes with the swing, over thirty decibels of it.
        let metal = Metal { sharp: 8, ..PLAIN };
        for size in [0.01, 0.02, 0.04, 0.08, 0.16, 0.28] {
            let mut magnet = Magnet::new(&metal);
            let [with, lags] = parts(&round(&metal, &mut magnet, size, 4096), 1);
            let (loss, law) = (lags / with, metal.loss(size) * size / with);
            assert!((loss / law - 1.0).abs() < 0.12, "{size}: {loss}, {law}");
        }
    }

    #[test]
    fn its_third_harmonic_keeps_step_with_what_it_loses() {
        // For Rayleigh's loop the third is a fifth of the lagging part,
        // which in the voltage of a coil is Jordan's six tenths.
        let metal = Metal { sharp: 8, ..PLAIN };
        for size in [0.04, 0.08, 0.16] {
            let mut magnet = Magnet::new(&metal);
            let cycle = round(&metal, &mut magnet, size, 4096);
            let lags = parts(&cycle, 1)[1];
            let [s, c] = parts(&cycle, 3);
            let third = s.hypot(c) / lags;
            assert!((third - 0.2).abs() < 0.03, "{size}: {third}");
        }
    }

    #[test]
    fn a_swing_never_gives_back_more_than_it_was_given() {
        // Any path that comes back to where it began has cost something.
        let mut magnet = Magnet::new(&PLAIN);
        let path = |i: usize| {
            let t = i as f64 / 4000.0;
            0.7 * (TAU * t).sin() * (TAU * 7.3 * t).cos() + 0.2 * (TAU * 31.0 * t).sin()
        };
        let (mut spent, mut flux) = (0.0, 0.0);
        for i in 0..40_000 {
            let to = path(i);
            let took = to + magnet.takes(&PLAIN, to).0;
            magnet.goes(&PLAIN, to);
            spent += took * (to - flux);
            flux = to;
        }
        assert!(spent > 0.0, "{spent}");
    }

    #[test]
    fn a_small_swing_inside_a_large_one_closes_on_itself() {
        // Up, down a little and back: it comes back to the current it
        // left at, and goes on as if it had not been away.
        let mut magnet = Magnet::new(&PLAIN);
        let mut at = |flux: f64| {
            let took = flux + magnet.takes(&PLAIN, flux).0;
            magnet.goes(&PLAIN, flux);
            took
        };
        at(0.5);
        let left = at(0.6);
        let away = at(0.45);
        let back = at(0.6);
        assert!((back - left).abs() < 1e-12, "{left} and {back}");
        assert!(away < left - 0.1);
        let mut other = Magnet::new(&PLAIN);
        for flux in [0.5, 0.6, 0.7] {
            other.goes(&PLAIN, flux);
        }
        at(0.7);
        assert_eq!(magnet, other);
    }

    #[test]
    fn a_loud_sound_stopped_short_leaves_it_magnetised() {
        let mut magnet = Magnet::new(&PLAIN);
        assert_eq!(magnet.left(&PLAIN), 0.0);
        magnet.goes(&PLAIN, 0.8);
        let left = magnet.left(&PLAIN);
        assert!(left > 0.03 && left < PLAIN.within, "{left}");
        // Let down slowly, as a tape head is, it is as good as clean.
        let mut size = 0.8;
        let mut i = 0;
        while size > 1e-4 {
            magnet.goes(&PLAIN, size * (TAU * i as f64 / 64.0).sin());
            size *= 0.999;
            i += 1;
        }
        let clean = magnet.left(&PLAIN).abs();
        assert!(clean < 0.02 * left, "{clean} after {left}");
    }

    #[test]
    fn left_magnetised_a_quiet_sound_gains_an_even_harmonic() {
        let second = |loud: f64| {
            let mut magnet = Magnet::new(&PLAIN);
            magnet.goes(&PLAIN, loud);
            let rest = magnet.left(&PLAIN);
            let mut cycle = Vec::new();
            for i in 0..8192 {
                let flux = rest + 0.2 * (TAU * i as f64 / 4096.0).sin();
                let took = flux + magnet.takes(&PLAIN, flux).0;
                magnet.goes(&PLAIN, flux);
                if i >= 4096 {
                    cycle.push(took);
                }
            }
            let [s, c] = parts(&cycle, 2);
            s.hypot(c)
        };
        assert!(second(0.0) < 1e-12);
        assert!(second(1.0) > 1e-6, "{}", second(1.0));
    }

    #[test]
    fn full_it_is_no_better_than_air_and_the_slope_is_the_curves_own() {
        let magnet = Magnet::new(&PLAIN);
        let (_, slope) = magnet.takes(&PLAIN, 6.0);
        assert!((1.0 + slope - PLAIN.full).abs() < 1.0, "{slope}");
        for flux in [-1.1, -0.4, 0.07, 0.33, 0.8, 1.3] {
            let step = 1e-7;
            let (low, high) = (
                magnet.takes(&PLAIN, flux - step).0,
                magnet.takes(&PLAIN, flux + step).0,
            );
            let (_, slope) = magnet.takes(&PLAIN, flux);
            let found = (high - low) / (2.0 * step);
            assert!((slope - found).abs() < 1e-3 * (1.0 + slope.abs()), "{flux}");
        }
    }

    #[test]
    fn dust_fills_as_its_maker_draws_it() {
        // How easy it still is to magnetise a little further, against a
        // steady push in oersted: 100 / (1 + 4.061e-5 H^2.518) in a
        // hundred. One of ours is 60 oersted.
        let easy = |push: f64| 1.0 / (1.0 + 4.061e-5 * push.powf(2.518));
        let bare = Metal { gives: 0.0, ..DUST };
        let magnet = Magnet::new(&bare);
        let (mut flux, mut push) = (0.0, 0.0);
        for (upto, within) in [(20.0, 0.04), (40.0, 0.04), (55.0, 0.04), (80.0, 0.1)] {
            while push < upto {
                let step = 0.001;
                flux += easy(push + 0.5 * step) * step / 60.0;
                push += step;
            }
            let ours = 1.0 / (1.0 + magnet.takes(&bare, flux).1);
            let theirs = easy(push);
            assert!(
                (ours / theirs - 1.0).abs() < within,
                "{push}: {ours}, {theirs}"
            );
        }
    }

    #[test]
    fn what_each_metal_loses_is_as_published() {
        // Legg's share for dust at a hundred gauss: 1.6e-6 times how
        // easy it is, times the gauss, over a turn.
        let legg = 1.6e-6 * 125.0 * 100.0 / TAU;
        let ours = DUST.loss(100.0 / 7500.0);
        assert!((ours / legg - 1.0).abs() < 0.02, "{ours}, {legg}");
        // And what holds each on, in oersted: a push of one is what
        // would fill it were it as easy as at rest.
        for (metal, oersted) in [(DUST, 0.3), (NICKEL, 0.03), (STEEL, 0.41)] {
            let one = metal.tesla * 1e4 / metal.full;
            let ours = metal.holds_on() * one;
            assert!((ours / oersted - 1.0).abs() < 0.02, "{ours}, {oersted}");
        }
        // Steel drags the most at any small swing, and nickel the least.
        for flux in [0.005, 0.02, 0.04] {
            assert!(STEEL.loss(flux) > 5.0 * DUST.loss(flux));
            assert!(DUST.loss(flux) > 3.0 * NICKEL.loss(flux));
        }
    }

    #[test]
    fn how_far_it_says_it_reaches_is_how_slowly_its_harmonics_fall() {
        for metal in [DUST, NICKEL, STEEL] {
            let bare = Metal {
                gives: 0.0,
                ..metal
            };
            let magnet = Magnet::new(&bare);
            assert_eq!(bare.reach(0.1 * bare.turns().0), 0.0);
            let mut was = 0.0;
            for push in [0.5, 1.0, 2.0, 8.0] {
                // The flux a sine of current makes in it.
                let size = push * bare.turns().0;
                let (mut most, mut flux) = (0.0f64, 0.0f64);
                let n = 4096;
                let cycle: Vec<f64> = (0..n)
                    .map(|i| {
                        let want = size * (TAU * i as f64 / n as f64).sin();
                        for _ in 0..60 {
                            let (more, slope) = magnet.takes(&bare, flux);
                            flux -= (flux + more - want) / (1.0 + slope);
                        }
                        most = most.max(flux.abs());
                        flux
                    })
                    .collect();
                let reach = bare.reach(most);
                assert!(reach >= was, "{metal:?} at {push}");
                was = reach;
                let harmonic = |h: usize| {
                    let [s, c] = parts(&cycle, h);
                    s.hypot(c)
                };
                let most = |from: usize| {
                    (from..from + 16)
                        .step_by(2)
                        .map(harmonic)
                        .fold(1e-16, f64::max)
                };
                let (near, far) = (most(9), most(41));
                if far > 1e-13 {
                    let falls = (std::f64::consts::PI / (2.0 * reach as f64)).asinh();
                    let fell = (near / far).ln() / 32.0;
                    assert!(fell > 0.8 * falls, "{metal:?} {push}: {fell}, said {falls}");
                }
            }
        }
    }

    #[test]
    fn what_holds_a_full_core_is_what_it_says() {
        // From full, with the curve of the metal itself taken out.
        let mut magnet = Magnet::new(&PLAIN);
        magnet.goes(&PLAIN, 2.0);
        magnet.goes(&PLAIN, 0.0);
        let took = magnet.takes(&PLAIN, 0.0).0;
        let said = PLAIN.holds_on();
        assert!((took + said).abs() < 0.03 * said, "{took}, {said}");
    }
}
