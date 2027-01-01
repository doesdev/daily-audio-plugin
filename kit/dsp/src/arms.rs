//! Bands that share a circuit. In a passive equaliser each band is a
//! coil, a capacitor and a resistor in a row, and they all meet at one
//! point. What reaches that point is what is heard, so whatever one
//! band does there the others feel: two lifts side by side come to
//! hardly more than one, a band is broader the less it is turned up,
//! and a cut is far narrower than the lift that mirrors it. Bands in a
//! row (`Coils`) do none of that.
//!
//! The point (`Node`) is fed through a resistor and loaded to ground,
//! so with no band there it stands well under what comes in: that loss
//! is all the lift there can ever be. A band (`Arm`) runs from the
//! point to the input, which lifts, or to ground, which cuts, and the
//! less it resists the more it does.
//!
//! Each arm is solved for as `Inductor` is, by the flux in its coil and
//! the charge on its capacitor, with the trapezoidal rule set right at
//! its own pitch; and since they meet at one point there is one unknown
//! a sample, however many there are. A coil here fills by the same law
//! as the kit's other coils (`CoilShape`), and as one fills, the point
//! moves and every other band feels it in the same sample.
//!
//! It bends the sound, so a plugin runs it through the kit's oversampler
//! (`docs/quality.md`), and at the plain rate a band near the top of
//! hearing is cramped: at 96 kHz it is within 0.4 dB to 16 kHz.

use crate::inductor::{LAG, STEEL_LOSS, STIFF, filled};
use crate::{Breaking, Breaks, COIL_FLOOR, CoilShape, Lag, Reach, coil_push};
use std::f64::consts::{PI, TAU};

/// The point the bands meet at, in ohms: what feeds it from the input,
/// and all that loads it to ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub fed: f64,
    pub loaded: f64,
}

impl Node {
    // Everything that hangs on it with no band there, as a conductance.
    fn holds(&self) -> f64 {
        1.0 / self.fed + 1.0 / self.loaded
    }

    /// What reaches it with no band there, of one that comes in.
    pub fn flat(&self) -> f64 {
        1.0 / (self.fed * self.holds())
    }

    /// The most any band can lift, in dB, with nothing left to resist.
    pub fn most_db(&self) -> f64 {
        -20.0 * self.flat().log10()
    }

    /// How much an arm of its own has to resist, all told, to lift or
    /// cut by `gain_db` at its pitch. None at no gain at all, or for a
    /// lift past the most there is.
    pub fn ohms(&self, gain_db: f64) -> Option<f64> {
        let gain = 10f64.powf(gain_db.abs() / 20.0);
        if gain <= 1.0 {
            return None;
        }
        let ohms = match gain_db > 0.0 {
            true => (1.0 / self.flat() - gain) / (self.holds() * (gain - 1.0)),
            false => 1.0 / (self.holds() * (gain - 1.0)),
        };
        (ohms > 0.0).then_some(ohms)
    }
}

/// One band: what it resists in all, its coil and its capacitor, and
/// how much of the input its far end sits at: one at the input, nought
/// at ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arm {
    pub ohms: f64,
    pub henries: f64,
    pub farads: f64,
    pub from: f64,
}

impl Arm {
    /// The pitch it rings at.
    pub fn hz(&self) -> f64 {
        1.0 / (TAU * (self.henries * self.farads).sqrt())
    }

    /// How much its coil, or its capacitor, resists at that pitch.
    pub fn rings_at(&self) -> f64 {
        (self.henries / self.farads).sqrt()
    }
}

/// What the point does at a pitch with these arms on it, over what it
/// does with none: how much, and how far round, as a real and an
/// imaginary part. The circuit's own, with no filter in the way.
pub fn arms_at(node: &Node, arms: &[Arm], hz: f64) -> [f64; 2] {
    let w = TAU * hz;
    let (mut top, mut all) = ([1.0 / node.fed, 0.0], [node.holds(), 0.0]);
    for arm in arms {
        let across = w * arm.henries - 1.0 / (w * arm.farads);
        let size = arm.ohms * arm.ohms + across * across;
        let lets = [arm.ohms / size, -across / size];
        for n in 0..2 {
            top[n] += arm.from * lets[n];
            all[n] += lets[n];
        }
    }
    let size = (all[0] * all[0] + all[1] * all[1]) * node.flat();
    [
        (top[0] * all[0] + top[1] * all[1]) / size,
        (top[1] * all[0] - top[0] * all[1]) / size,
    ]
}

// One arm as it runs.
// How much harder a core is to magnetise when it is full.
const HARDER: f64 = 1.0 / COIL_FLOOR as f64 - 1.0;

#[derive(Debug, Clone, Copy)]
struct Run {
    arm: Option<Arm>,
    // How fast it rings, how damped it is by what it resists, and what
    // turns its current, counted in volts, into one the point feels.
    g: f64,
    k: f64,
    rings: f64,
    from: f64,
    push: f64,
    iron: f64,
    // The same as the loop wants them, worked out when it is set and
    // not every sample: a division costs what ten sums do.
    stands: f64,
    lets: f64,
    stiff: f64,
    back: f64,
    play: f64,
    // What it remembers: the flux in the coil and the charge on the
    // capacitor, both counted in volts, as the filter's sums.
    flux: f64,
    charge: f64,
    full: f64,
    steel: Lag,
    lag: f64,
    at: f64,
    breaks: Breaks,
}

// What an arm says to the point, with the division that both the point
// and its own flux want left undone: the current it lets through is
// `hard` times its flux less `back`, and its flux is `asks` less `g`
// times where the point stands, all over `under`.
#[derive(Debug, Clone, Copy)]
struct Says {
    hard: f64,
    back: f64,
    asks: f64,
    under: f64,
}

// One that is off lets nothing through.
const SILENT: Says = Says {
    hard: 0.0,
    back: 0.0,
    asks: 0.0,
    under: 1.0,
};

// What takes the steel's stiffness back out of how hard a core is to
// magnetise at rest.
fn eased(coil: &CoilShape) -> f64 {
    1.0 / (1.0 + STIFF * coil.iron.clamp(0.0, 1.0) as f64)
}

impl Run {
    fn new(rate: f32) -> Self {
        Self {
            arm: None,
            g: 0.0,
            k: 0.0,
            rings: 1.0,
            from: 0.0,
            push: 0.0,
            iron: 0.0,
            stands: 0.0,
            lets: 1.0,
            stiff: 0.0,
            back: 0.0,
            play: 0.0,
            flux: 0.0,
            charge: 0.0,
            full: 0.0,
            steel: Lag::default(),
            lag: 0.0,
            at: 0.0,
            breaks: Breaks::new(rate, Breaking::Corners),
        }
    }

    fn reset(&mut self) {
        (self.flux, self.charge, self.full) = (0.0, 0.0, 0.0);
        (self.lag, self.at) = (0.0, 0.0);
        self.steel = Lag::default();
        self.breaks.reset();
    }

    fn set(&mut self, arm: Option<Arm>, coil: &CoilShape, rate: f64) {
        let Some(arm) = arm else {
            if self.arm.take().is_some() {
                self.reset();
            }
            return;
        };
        let hz = arm.hz().clamp(1.0, 0.45 * rate);
        self.g = (PI * hz / rate).tan();
        self.rings = arm.rings_at();
        self.k = arm.ohms / self.rings;
        self.from = arm.from;
        self.push = coil_push(coil, hz);
        self.iron = coil.iron.clamp(0.0, 1.0) as f64;
        self.stands = self.k + self.g;
        self.lets = 1.0 / self.rings;
        self.stiff = STIFF * self.iron;
        self.back = self.stiff * eased(coil);
        self.play = LAG * self.iron / self.push.max(1e-9);
        if self.iron <= 0.0 {
            self.breaks.reset();
        }
        self.arm = Some(arm);
    }

    // How hard the core is to magnetise when this full, with steel's
    // stiffness inside its play, as `Inductor` has it.
    #[inline]
    fn says(&self, x: f64, full: f64, back: f64, eased: f64) -> Says {
        let hard = (1.0 + HARDER * full + self.stiff) * eased;
        let damps = self.stands + STEEL_LOSS * self.iron * full;
        Says {
            hard,
            back,
            asks: self.g * (x * self.from - self.charge + damps * back) + self.flux,
            under: 1.0 + self.g * hard * damps,
        }
    }

    // The same with nothing of steel in it.
    #[inline]
    fn says_plain(&self, x: f64, full: f64) -> Says {
        let hard = 1.0 + HARDER * full;
        Says {
            hard,
            back: 0.0,
            asks: self.g * (x * self.from - self.charge) + self.flux,
            under: 1.0 + self.g * hard * self.stands,
        }
    }
}

/// `N` arms meeting at one node, run on a sound.
#[derive(Debug, Clone, Copy)]
pub struct Arms<const N: usize> {
    rate: f64,
    holds: f64,
    // What comes in and what goes out are multiplied by, the one over
    // what feeds the point and the other over what it lets through.
    feeds: f64,
    lifts: f64,
    eased: f64,
    runs: [Run; N],
    coil: CoilShape,
}

impl<const N: usize> Arms<N> {
    pub fn new(rate: f32, node: Node) -> Self {
        Self {
            rate: (rate as f64).max(1.0),
            holds: node.holds(),
            feeds: 1.0 / node.fed,
            lifts: 1.0 / node.flat(),
            eased: eased(&CoilShape::default()),
            runs: [Run::new(rate); N],
            coil: CoilShape::default(),
        }
    }

    pub fn reset(&mut self) {
        self.runs.iter_mut().for_each(Run::reset);
    }

    /// Sets arm `index`, or takes it off the point, which empties it.
    /// Taken off while it still does something it clicks: bring what it
    /// resists up first, and then it is gone already. Cheap enough for
    /// every sample.
    pub fn set(&mut self, index: usize, arm: Option<Arm>) {
        if let Some(run) = self.runs.get_mut(index) {
            run.set(arm, &self.coil, self.rate);
        }
    }

    /// What every arm's coil is wound on and how hard it is pushed.
    pub fn wind(&mut self, coil: &CoilShape) {
        if *coil == self.coil {
            return;
        }
        self.coil = *coil;
        self.eased = eased(coil);
        for run in &mut self.runs {
            run.set(run.arm, coil, self.rate);
        }
    }

    /// One sample: what the point stands at, over what it would with no
    /// arm on it, so that with none this is the sound itself. In
    /// doubles, for what comes next to bend.
    #[inline]
    pub fn next(&mut self, x: f64) -> f64 {
        if self.runs.iter().all(|run| run.arm.is_none()) {
            return x;
        }
        let filling = self.coil.drive > 0.0;
        let steel = filling && self.coil.iron > 0.0;
        // Twice round, as `Inductor` goes: the cores as full as they
        // last were say where the point stands, and that says how full
        // they are. Once does with no core to fill. And steel's lag,
        // once found, is felt by them all.
        let turns = 1 + filling as usize + steel as usize;
        let mut full: [f64; N] = std::array::from_fn(|n| self.runs[n].full);
        let mut lag: [f64; N] = std::array::from_fn(|n| self.runs[n].lag);
        let mut says = [SILENT; N];
        let mut point = 0.0;
        let mut flux = [0.0; N];
        let eased = self.eased;
        let feeds = x * self.feeds;
        for turn in 0..turns {
            for (n, run) in self.runs.iter().enumerate() {
                if run.arm.is_none() {
                    continue;
                }
                says[n] = match steel {
                    true => run.says(x, full[n], run.back * lag[n], eased),
                    // With no drive the play has no end, and what is
                    // left of steel is nothing.
                    false => run.says_plain(x, full[n]),
                };
            }
            // Every arm's share is over an `under` of its own. Brought
            // over all of them at once, where the point stands is one
            // division, which waits for no other: a processor does the
            // arms' own beside it.
            let mut unders = 1.0;
            let mut feeds = feeds;
            for (run, says) in self.runs.iter().zip(&says) {
                unders *= says.under;
                feeds -= says.back * run.lets;
            }
            let (mut pushed, mut held) = (feeds * unders, self.holds * unders);
            for (n, run) in self.runs.iter().enumerate() {
                let mut lets = says[n].hard * run.lets;
                for (_, says) in says.iter().enumerate().filter(|(m, _)| *m != n) {
                    lets *= says.under;
                }
                pushed += lets * says[n].asks;
                held += lets * run.g;
            }
            point = pushed / held;
            let overs = says.map(|says| 1.0 / says.under);
            for (n, run) in self.runs.iter_mut().enumerate() {
                if run.arm.is_none() {
                    continue;
                }
                flux[n] = (says[n].asks - run.g * point) * overs[n];
                if !filling || turn == 2 {
                    continue;
                }
                full[n] = filled((flux[n] * run.push).abs(), run.iron);
                if steel {
                    lag[n] = match turn {
                        0 => run.steel.about(flux[n], run.play),
                        _ => run.steel.bounded(run.at, flux[n], run.play),
                    };
                }
            }
        }
        for (n, run) in self.runs.iter_mut().enumerate() {
            if run.arm.is_none() {
                continue;
            }
            let current = says[n].hard * flux[n] - says[n].back;
            let across = run.g * current + run.charge;
            run.flux = 2.0 * flux[n] - run.flux;
            run.charge = 2.0 * across - run.charge;
            (run.full, run.lag, run.at) = (full[n], lag[n], flux[n]);
            if !steel {
                continue;
            }
            run.breaks.ease();
            if let Some((corner, bend)) = run.steel.broke() {
                // A corner in the current is one in where the point
                // stands. Counted twice over, as `Inductor` counts it.
                let lift = run.lets * self.lifts / self.holds;
                let heard = 2.0 * lift * run.back * self.rate;
                let steep = heard * self.rate;
                run.breaks.add(corner * heard * heard, bend * steep * steep);
            }
        }
        let out = point * self.lifts;
        match out.is_finite() {
            true => out,
            false => {
                self.reset();
                0.0
            }
        }
    }

    /// How full arm `index`'s core is now, 0 to 1, for a meter.
    pub fn full(&self, index: usize) -> f32 {
        self.runs.get(index).map_or(0.0, |run| run.full as f32)
    }

    /// The furthest any core stood up its curve at the last sample, and
    /// the corners they have all lately made, for `Need`.
    #[inline]
    pub fn reach(&self) -> Reach {
        self.runs
            .iter()
            .filter(|run| run.arm.is_some())
            .map(|run| run.breaks.reach((run.at * run.push).abs() as f32))
            .fold(Reach::default(), Reach::with)
    }
}

impl<const N: usize> crate::Bend for Arms<N> {
    // The flux and the charge are the sound's own, and stay.
    fn retune(&mut self, rate: f32) {
        let was = self.rate;
        self.rate = (rate as f64).max(1.0);
        for run in &mut self.runs {
            run.steel.retune(was / self.rate);
            run.breaks.retune(rate);
            run.set(run.arm, &self.coil, self.rate);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A console's: 3.3k in, 620 ohms and an amplifier's 3k to ground.
    const NODE: Node = Node {
        fed: 3300.0,
        loaded: 620.0 * 3000.0 / 3620.0,
    };
    const LOW: (f64, f64) = (2.06, 3.3e-6);
    const MID: (f64, f64) = (0.19, 0.033e-6);
    const MID_UNDER: (f64, f64) = (0.19, 0.1e-6);
    const HIGH: (f64, f64) = (0.0507, 0.056e-6);
    const HIGH_OVER: (f64, f64) = (0.0507, 0.02e-6);
    const TOP: (f64, f64) = (0.0507, 0.0047e-6);

    fn arm(gain_db: f64, (henries, farads): (f64, f64)) -> Arm {
        Arm {
            ohms: NODE.ohms(gain_db).unwrap(),
            henries,
            farads,
            from: (gain_db > 0.0) as u8 as f64,
        }
    }

    fn said(arms: &[Arm], hz: f64) -> [f64; 2] {
        let [re, im] = arms_at(&NODE, arms, hz);
        [20.0 * re.hypot(im).log10(), im.atan2(re).to_degrees()]
    }

    // How loud a tone comes out at its pitch and three times it, in dB
    // over how loud it went in.
    fn through(arms: &[Arm], coil: CoilShape, rate: f32, hz: f64, level: f64) -> [f64; 2] {
        let mut run = Arms::<3>::new(rate, NODE);
        run.wind(&coil);
        for (n, arm) in arms.iter().enumerate() {
            run.set(n, Some(*arm));
        }
        let n = rate as usize;
        let (mut sums, mut weighed) = ([[0.0f64; 2]; 2], 0.0);
        for i in 0..2 * n {
            let at = TAU * hz * i as f64 / rate as f64;
            let y = run.next(level * at.sin());
            if i >= n {
                // Eased in and out, so that a pitch with no whole number
                // of turns in the second does not spill into another.
                let eased = (PI * (i - n) as f64 / n as f64).sin().powi(6);
                weighed += eased;
                for (sum, by) in sums.iter_mut().zip([1.0, 3.0]) {
                    sum[0] += eased * y * (at * by).sin();
                    sum[1] += eased * y * (at * by).cos();
                }
            }
        }
        sums.map(|[s, c]| 20.0 * (2.0 * s.hypot(c) / weighed / level).max(1e-12).log10())
    }

    // A circuit worked out apart from this, by hand and by another
    // program: the pitch, the gain in dB and how far round in degrees.
    type Worked = (&'static str, Vec<Arm>, [(f64, f64, f64); 6]);
    // One of its phases, in degrees, happens to read as minus tau.
    #[allow(clippy::approx_constant)]
    fn worked() -> Vec<Worked> {
        vec![
            (
                "a lift of 16 at 60 Hz",
                vec![arm(16.0, LOW)],
                [
                    (20.0, 5.1589, 43.583),
                    (35.566, 10.5244, 44.232),
                    (63.246, 15.9543, -5.003),
                    (112.468, 9.7096, -45.521),
                    (355.656, 1.9153, -30.352),
                    (2000.0, 0.0722, -6.283),
                ],
            ),
            (
                "a cut of 16 at 60 Hz",
                vec![arm(-16.0, LOW)],
                [
                    (20.0, -0.2475, -11.562),
                    (35.566, -1.2588, -25.193),
                    (63.246, -14.4409, 27.741),
                    (112.468, -0.9911, 22.564),
                    (355.656, -0.0588, 5.670),
                    (2000.0, -0.0018, 0.985),
                ],
            ),
            (
                "a lift of 6 at 2 kHz",
                vec![arm(6.0, MID)],
                [
                    (200.0, 0.1805, 6.631),
                    (632.456, 1.5915, 17.136),
                    (1124.683, 3.8939, 18.526),
                    (2000.0, 5.9998, 0.237),
                    (3556.559, 3.9441, -18.421),
                    (11246.826, 0.5633, -11.322),
                ],
            ),
            (
                "a lift of 12 at 10 kHz",
                vec![arm(12.0, TOP)],
                [
                    (632.456, 0.0207, 3.060),
                    (2000.0, 0.2166, 9.807),
                    (3556.559, 0.7596, 17.932),
                    (6324.555, 3.2813, 32.785),
                    (11246.826, 10.7725, -22.310),
                    (20000.0, 2.0344, -27.613),
                ],
            ),
            (
                "all three",
                vec![arm(12.0, LOW), arm(-9.0, MID_UNDER), arm(9.0, HIGH_OVER)],
                [
                    (20.0, 5.3999, 36.376),
                    (112.468, 8.9624, -33.119),
                    (632.456, -0.0554, -20.034),
                    (1124.683, -7.7813, 1.823),
                    (3556.559, 7.4570, 25.823),
                    (11246.826, 4.1617, -27.019),
                ],
            ),
            (
                "two side by side",
                vec![arm(12.0, MID), arm(12.0, HIGH)],
                [
                    (200.0, 0.6230, 17.291),
                    (632.456, 4.2030, 38.354),
                    (1124.683, 8.3947, 41.176),
                    (2000.0, 13.1815, 7.519),
                    (3556.559, 12.1753, -16.863),
                    (11246.826, 4.2311, -37.346),
                ],
            ),
        ]
    }

    const PLAIN: CoilShape = CoilShape {
        drive: 0.0,
        size: 100.0,
        iron: 0.0,
    };

    #[test]
    fn the_circuit_is_the_one_worked_out_apart_from_it() {
        assert!((NODE.most_db() - 17.411).abs() < 0.001);
        for (which, arms, at) in worked() {
            for (hz, db, turn) in at {
                let [got, round] = said(&arms, hz);
                assert!((got - db).abs() < 0.001, "{which} at {hz}: {got}, {db}");
                assert!((round - turn).abs() < 0.02, "{which} at {hz}: {round}");
            }
        }
    }

    #[test]
    fn what_an_arm_resists_is_what_it_takes_for_the_gain_asked() {
        for (db, ohms) in [
            (16.0, 93.2),
            (-16.0, 83.7),
            (12.0, 513.3),
            (-12.0, 149.1),
            (6.0, 2424.4),
            (-6.0, 446.7),
        ] {
            let got = NODE.ohms(db).unwrap();
            assert!((got - ohms).abs() < 0.1, "{db}: {got}");
            let own = arm(db, LOW);
            assert!((said(&[own], own.hz())[0] - db).abs() < 1e-9);
        }
        for db in [0.0, 17.5, 40.0] {
            assert_eq!(NODE.ohms(db), None, "{db}");
        }
    }

    #[test]
    fn a_sound_through_it_is_changed_as_the_circuit_would_change_it() {
        for (which, arms, at) in worked() {
            for (hz, db, _) in at.into_iter().filter(|(hz, ..)| *hz < 16_000.0) {
                for (rate, off) in [(96_000.0, 0.4), (192_000.0, 0.1)] {
                    let [got, third] = through(&arms, PLAIN, rate, hz, 1.0);
                    assert!((got - db).abs() < off, "{which} at {hz}: {got}, not {db}");
                    assert!(third < -120.0, "{which} at {hz}: it bends, {third}");
                }
            }
        }
    }

    #[test]
    fn with_no_arm_on_it_the_sound_goes_through_to_the_bit() {
        let mut run = Arms::<3>::new(96_000.0, NODE);
        run.wind(&CoilShape {
            drive: 1.0,
            iron: 1.0,
            ..PLAIN
        });
        for x in [0.3, -0.7, 1e-9, 0.0] {
            assert_eq!(run.next(x), x);
        }
    }

    #[test]
    fn an_arm_brought_down_to_nothing_and_taken_off_is_not_heard_going() {
        // From a lift of 12 to none over 12 ms, taken off at a
        // hundredth of a dB: no sample is further from the last than
        // the note and the lift themselves would take it.
        let rate = 96_000.0;
        let mut run = Arms::<3>::new(rate, NODE);
        let (mut last, mut most) = (0.0f64, 0.0f64);
        for i in 0..9600 {
            let gain = 12.0 - 12.0 * ((i as f64 - 4800.0) / 1152.0).clamp(0.0, 1.0);
            run.set(0, (gain > 0.01).then(|| arm(gain, LOW)));
            let y = run.next(0.25 * (TAU * 60.0 * i as f64 / rate as f64).sin());
            if i > 2400 {
                most = most.max((y - last).abs());
            }
            last = y;
        }
        let note = TAU * 60.0 / rate as f64;
        assert!(most < 1.3 * note, "the biggest step is {}", most / note);
    }

    #[test]
    fn a_lifted_coil_works_far_harder_than_a_cut_one() {
        // A lift's coil stands between the input and the point, and a
        // cut's between the point and ground, where 17 dB is lost.
        let coil = CoilShape {
            drive: 0.3,
            ..PLAIN
        };
        let up = through(&[arm(12.0, LOW)], coil, 96_000.0, 60.0, 0.5);
        let down = through(&[arm(-12.0, LOW)], coil, 96_000.0, 60.0, 0.5);
        assert!(up[1] > -60.0, "the lift's third harmonic: {}", up[1]);
        assert!(up[1] > down[1] + 24.0, "{} and {}", up[1], down[1]);
    }

    #[test]
    fn quiet_a_driven_coil_is_still_the_circuit() {
        for iron in [0.0, 1.0] {
            let coil = CoilShape {
                drive: 0.6,
                iron,
                ..PLAIN
            };
            for (which, arms, at) in worked() {
                for (hz, db, _) in at.into_iter().filter(|(hz, ..)| *hz < 10_000.0) {
                    // Steel is a hair stiffer inside its play.
                    let off = 0.4 + 1.6 * iron as f64;
                    let [got, third] = through(&arms, coil, 192_000.0, hz, 1e-5);
                    assert!((got - db).abs() < off, "{which} at {hz}: {got}, {db}");
                    assert!(third < -80.0, "{which} at {hz}: {third}");
                }
            }
        }
    }

    #[test]
    fn a_full_coil_moves_the_bands_beside_it_through_the_point_they_share() {
        // A quiet tone over a loud low note that fills the low coil:
        // the top band has a core of its own that is all but empty, and
        // is still moved, as it is not where bands only stand in a row.
        let coil = CoilShape {
            drive: 0.6,
            ..PLAIN
        };
        let rate = 96_000.0;
        let heard = |loud: f64| {
            let mut run = Arms::<3>::new(rate, NODE);
            run.wind(&coil);
            run.set(0, Some(arm(16.0, LOW)));
            run.set(1, Some(arm(12.0, MID_UNDER)));
            let (mut s, mut c) = (0.0, 0.0);
            for i in 0..192_000 {
                let t = TAU * i as f64 / rate as f64;
                let y = run.next(loud * (60.0 * t).sin() + 0.001 * (400.0 * t).sin());
                if i >= 96_000 {
                    s += y * (400.0 * t).sin();
                    c += y * (400.0 * t).cos();
                }
            }
            20.0 * (s.hypot(c) / 48_000.0 / 0.001).log10()
        };
        let (alone, beside) = (heard(0.0), heard(0.7));
        assert!((alone - beside).abs() > 0.5, "{alone} and {beside}");
    }

    #[test]
    fn it_never_runs_away_however_hard_it_is_pushed() {
        for iron in [0.0, 0.5, 1.0] {
            let mut run = Arms::<3>::new(96_000.0, NODE);
            run.wind(&CoilShape {
                drive: 1.0,
                size: 1000.0,
                iron,
            });
            for (n, band) in [LOW, MID, TOP].into_iter().enumerate() {
                run.set(n, Some(arm(16.0, band)));
            }
            let mut odd = 7u64;
            for i in 0..96_000 {
                odd = odd.wrapping_mul(6364136223846793005).wrapping_add(11);
                let x = match i < 48_000 {
                    true => (odd >> 33) as f64 / (1u64 << 30) as f64 - 1.0,
                    false => 0.0,
                };
                let y = run.next(4.0 * x);
                // A passive network gives back no more than comes in.
                assert!(y.abs() * NODE.flat() < 12.0, "{iron}: {y} at {i}");
                if i > 90_000 {
                    assert!(y.abs() < 0.05, "{iron}: still ringing, {y}");
                }
            }
        }
    }

    #[test]
    fn a_quiet_note_has_no_hiss_under_it() {
        let mut run = Arms::<3>::new(768_000.0, NODE);
        run.wind(&CoilShape {
            drive: 0.3,
            ..PLAIN
        });
        run.set(0, Some(arm(12.0, LOW)));
        let hiss = crate::hiss(768_000.0, 40.0, 0.1, |x| run.next(x as f64) as f32);
        assert!(hiss < -120.0, "{hiss}");
    }
}
