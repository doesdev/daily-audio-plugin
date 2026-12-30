//! The faucet: Shaw's dripping tap as a mass on a spring. Water runs
//! into a hanging drop at the rate of the flow; the drop's weight
//! pulls it down against its surface, which holds it like a spring
//! and damps it; when it has stretched past `REACH` while still
//! moving down, a part of it in proportion to its momentum falls,
//! and what stays springs back up by as much as fell, still swinging.
//! A slow flow leaves the hanging water swinging for long between
//! drops, so each drop falls by how the last one left it: steady,
//! then in threes, in fives, in long and short pairs, then never the
//! same twice. Drip Feed's `ui/faucet.js` is the same sums for its
//! picture, and a test on each side holds the two to the same numbers.
//! Built first for Drip Feed, where a key held is the tap, and in the
//! kit since Trickle, where the sound coming in is the water.

use std::sync::OnceLock;

/// The pull of gravity, in the model's own units.
pub const G: f64 = 9.8;
/// How stiffly the drop's surface holds it.
pub const K: f64 = 6.6;
/// How much the surface damps its swing.
pub const DAMPING: f64 = 1.0;
/// How far the drop stretches before a part of it breaks away.
pub const REACH: f64 = 2.4;
/// How much falls, for the momentum it has when it breaks.
pub const BREAK: f64 = 0.4;
/// How far what stays springs back, for each unit of mass that fell.
pub const SPRING_BACK: f64 = 4.0;
/// What is always left hanging at the tap.
pub const LEAST: f64 = 0.2;
/// The flow at no Unrest, and at all of it.
pub const FLOW_STEADY: f64 = 1.25;
pub const FLOW_UNREST: f64 = 0.35;
/// The step the faucet is worked out at, in the model's time, in the
/// table, the picture and playing alike, so that all three drip the
/// same drops.
pub const STEP: f64 = 0.001;
/// Drops let go by before a pattern is read, so that it has settled.
pub const SETTLE: usize = 150;
/// Points of Unrest the table of mean intervals is worked out at.
pub const TABLE: usize = 41;

/// The flow for an Unrest of 0 to 1: less water, more unrest.
pub fn flow(unrest: f64) -> f64 {
    let u = unrest.clamp(0.0, 1.0);
    FLOW_STEADY + (FLOW_UNREST - FLOW_STEADY) * u
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Faucet {
    /// How far the drop hangs, from the tap down.
    pub x: f64,
    pub v: f64,
    /// How much water hangs.
    pub m: f64,
}

impl Default for Faucet {
    fn default() -> Self {
        Self::new()
    }
}

impl Faucet {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            v: 0.0,
            m: 1.0,
        }
    }

    /// Right at the point of letting a drop go, as a key is struck:
    /// the first drop falls with the key.
    pub fn primed() -> Self {
        Self {
            x: REACH,
            v: 0.5,
            m: 1.0,
        }
    }

    /// One step of `dt` at a flow of `q`. The mass of the drop that
    /// fell, if one did.
    pub fn step(&mut self, q: f64, dt: f64) -> Option<f64> {
        // The weight down, the surface up and its damping, and the
        // water coming in at rest slowing what hangs.
        let a = G - (DAMPING * self.v + K * self.x + q * self.v) / self.m;
        self.v += a * dt;
        self.x += self.v * dt;
        self.m += q * dt;
        if self.x >= REACH && self.v > 0.0 {
            let fell = (BREAK * self.m * self.v).clamp(0.0, self.m - LEAST);
            self.m -= fell;
            self.x -= SPRING_BACK * fell;
            return Some(fell);
        }
        None
    }

    /// How far the drop hangs, 0 at the tap and 1 where it breaks.
    pub fn swell(&self) -> f64 {
        (self.x / REACH).clamp(0.0, 1.0)
    }
}

/// A drop as it fell: when, in the model's time since the first, and
/// how much of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fell {
    pub at: f64,
    pub mass: f64,
}

/// The drops a faucet lets go from primed at `unrest`, at `STEP`,
/// after `skip` have fallen.
pub fn drops(unrest: f64, skip: usize, n: usize) -> Vec<Fell> {
    let q = flow(unrest);
    let mut f = Faucet::primed();
    let (mut t, mut out, mut seen) = (0.0, Vec::with_capacity(n), 0);
    // A flow this slow still lets one go within this long.
    let most = ((skip + n) as f64 * 40.0 / STEP) as usize;
    for _ in 0..most {
        t += STEP;
        if let Some(mass) = f.step(q, STEP) {
            seen += 1;
            if seen > skip {
                out.push(Fell { at: t, mass });
                if out.len() == n {
                    break;
                }
            }
        }
    }
    out
}

/// The times between drops, from the `SETTLE`th on.
pub fn intervals(unrest: f64, n: usize) -> Vec<f64> {
    let d = drops(unrest, SETTLE - 1, n + 1);
    d.windows(2).map(|w| w[1].at - w[0].at).collect()
}

/// One point of the table: the faucet just as its `SETTLE`th drop has
/// fallen, that drop, and how long a drop takes from there on average.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub faucet: Faucet,
    pub fell: f64,
    pub mean: f64,
}

/// The faucet from primed, at `STEP`, just as its `SETTLE`th drop has
/// fallen, and how much fell.
pub fn settled(unrest: f64) -> (Faucet, f64) {
    let q = flow(unrest);
    let mut f = Faucet::primed();
    let mut seen = 0;
    loop {
        if let Some(mass) = f.step(q, STEP) {
            seen += 1;
            if seen == SETTLE {
                return (f, mass);
            }
        }
    }
}

fn table() -> &'static [Point; TABLE] {
    static POINTS: OnceLock<[Point; TABLE]> = OnceLock::new();
    POINTS.get_or_init(|| {
        std::array::from_fn(|i| {
            let u = i as f64 / (TABLE - 1) as f64;
            let (faucet, fell) = settled(u);
            let iv = intervals(u, 200);
            let mean = iv.iter().sum::<f64>() / iv.len().max(1) as f64;
            Point { faucet, fell, mean }
        })
    })
}

/// Made before anything plays, so that the first block does not pay.
pub fn ready() {
    table();
}

/// The point of the table nearest `unrest`: where a struck key starts.
pub fn nearest(unrest: f64) -> Point {
    table()[(unrest.clamp(0.0, 1.0) * (TABLE - 1) as f64).round() as usize]
}

/// How long a drop takes on average at `unrest`, in the model's time:
/// what the faucet is slowed or hurried by to drip at the Rate.
pub fn mean_interval(unrest: f64) -> f64 {
    let t = table();
    let at = unrest.clamp(0.0, 1.0) * (TABLE - 1) as f64;
    let i = (at as usize).min(TABLE - 2);
    let f = at - i as f64;
    t[i].mean + (t[i + 1].mean - t[i].mean) * f
}

/// How many different times between drops there are in `iv`, to
/// within a hundredth of their mean: 1 is steady, 2 a long and short
/// pair, and many is never the same twice.
pub fn kinds(iv: &[f64]) -> usize {
    let mean = iv.iter().sum::<f64>() / iv.len().max(1) as f64;
    let mut seen: Vec<i64> = iv
        .iter()
        .map(|i| (i / mean * 100.0).round() as i64)
        .collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_primed_tap_lets_its_first_drop_go_at_once() {
        let mut f = Faucet::primed();
        assert!(f.step(flow(0.0), STEP).is_some());
    }

    #[test]
    fn with_plenty_of_water_the_drops_fall_evenly() {
        assert_eq!(kinds(&intervals(0.0, 40)), 1);
    }

    #[test]
    fn with_little_water_the_drops_are_not_all_alike() {
        assert!(kinds(&intervals(1.0, 40)) > 1);
    }

    #[test]
    fn something_always_stays_hanging_at_the_tap() {
        for u in [0.0, 0.5, 1.0] {
            let mut f = Faucet::primed();
            for _ in 0..200_000 {
                f.step(flow(u), STEP);
                assert!(f.m >= LEAST - 1e-12, "{u}: {}", f.m);
            }
        }
    }

    #[test]
    fn the_mean_interval_is_the_mean_of_the_drops_at_each_point() {
        for i in [0, 10, 20, 40] {
            let u = i as f64 / (TABLE - 1) as f64;
            let iv = intervals(u, 200);
            let mean = iv.iter().sum::<f64>() / iv.len() as f64;
            assert!((mean_interval(u) - mean).abs() < 1e-9, "{u}");
        }
    }
}
