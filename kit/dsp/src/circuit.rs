//! Any circuit of resistors, capacitors and coils, run on a sound as it
//! is wired. `Inductor` is one band and `Arms` is bands off one point;
//! a great many old equalisers are neither, and each would otherwise
//! want its sums worked by hand. Here a plugin says what is joined to
//! what (`Wiring`) and the kit works out the rest: what comes out for
//! what goes in, how full each coil's core is, and what each core makes
//! of that (`Metal`), all in the one sample.
//!
//! How: every capacitor and every coil is, for the length of a sample,
//! a resistor and a source (the trapezoidal rule), so what is left is
//! resistors, and those are solved once for each setting and not once a
//! sample. What remains each sample is a small table times what the
//! parts hold, and a few equations in the fluxes of the coils that
//! fill, solved together, since each coil feels the others. It is
//! Yeh's K-method with the table built from the wiring (Holters and
//! Zolzer, DAFx-11), and with flux and not current as what is looked
//! for, so that a core can remember.
//!
//! A resistor loses, a part that stores gives back what it was given,
//! and so does the rule they are worked by; so no wiring and no change
//! of it while it plays can run away.
//!
//! It bends the sound where a core fills, so a plugin runs it through
//! the kit's oversampler (`docs/quality.md`).

use crate::{Bend, Magnet, Metal, Reach};
use std::f64::consts::{PI, TAU};

/// The most points a wiring has, ground and the coils' own among them;
/// the most coils, capacitors and resistors.
pub const POINTS: usize = 18;
pub const COILS: usize = 5;
pub const CAPS: usize = 5;
pub const RESISTORS: usize = 24;
const STORES: usize = COILS + CAPS;

// A resistor of nothing is a wire of this, in ohms.
const WIRE: f64 = 1e-3;
// How long the corners a core has lately made are remembered, in
// seconds, as `Lag` has it.
const LATELY: f64 = 0.05;
// How near the flux is found, in shares of a full core: the step after
// one this short would be about its square.
const NEAR: f64 = 3e-6;

/// A coil between two points: how much inductance, what its wire
/// resists, and what its core loses to currents of its own, as a
/// resistor beside it (`f64::INFINITY` for none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wound {
    pub henries: f64,
    pub ohms: f64,
    pub beside: f64,
}

/// What a core is, and how much it holds before it is full: the square
/// of the flux that fills it over the inductance, in joules, which is
/// the core's own however many turns are on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Core {
    pub metal: Metal,
    pub joules: f64,
}

impl Core {
    /// A core of `metal`, so many cubic metres of it.
    pub fn of(metal: Metal, cubic_metres: f64) -> Self {
        Self {
            metal,
            joules: metal.holds(cubic_metres),
        }
    }

    // Whether it takes nothing an empty core would not.
    fn is_empty(&self) -> bool {
        self.metal.gives <= 0.0 && self.metal.full <= 1.0
    }

    /// The flux that fills it, in volt seconds, wound to `henries`.
    pub fn fills_at(&self, henries: f64) -> f64 {
        (self.joules * henries).sqrt()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Link<T> {
    from: usize,
    to: usize,
    part: T,
    // The pitch it is set right at, or nought.
    hz: f64,
}

/// What is joined to what. Point nought is ground; the sound comes from
/// a source of so many ohms into one point, and is heard at another.
/// Coils and capacitors go in numbered places, and what is in a place
/// keeps what it holds from one wiring to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wiring {
    resistors: [(usize, usize, f64); RESISTORS],
    count: usize,
    coils: [Option<Link<Wound>>; COILS],
    caps: [Option<Link<f64>>; CAPS],
    fed: usize,
    source: f64,
    heard: usize,
}

impl Wiring {
    /// A sound out of `source` ohms into point `fed`, heard at `heard`.
    pub fn new(fed: usize, source: f64, heard: usize) -> Self {
        Self {
            resistors: [(0, 0, 0.0); RESISTORS],
            count: 0,
            coils: [None; COILS],
            caps: [None; CAPS],
            fed,
            source,
            heard,
        }
    }

    /// A resistor. One without end is not there. Nor is one past the
    /// most there is room for, which is a mistake and is caught where
    /// that is looked for.
    pub fn resistor(mut self, from: usize, to: usize, ohms: f64) -> Self {
        debug_assert!(self.count < RESISTORS, "too many resistors");
        if from != to && ohms.is_finite() && self.count < RESISTORS {
            self.resistors[self.count] = (from, to, ohms.max(WIRE));
            self.count += 1;
        }
        self
    }

    /// A coil, in place `at`, set right at `hz` where one is given: the
    /// rule it is worked by reads a high pitch flat, and a part that
    /// rings at a known one is put right there.
    pub fn coil(mut self, at: usize, from: usize, to: usize, part: Wound, hz: f64) -> Self {
        self.coils[at] = Some(Link { from, to, part, hz });
        self
    }

    /// A capacitor, in farads, in place `at`.
    pub fn cap(mut self, at: usize, from: usize, to: usize, farads: f64, hz: f64) -> Self {
        self.caps[at] = Some(Link {
            from,
            to,
            part: farads,
            hz,
        });
        self
    }

    fn points(&self) -> usize {
        let resistors = self.resistors[..self.count]
            .iter()
            .map(|(a, b, _)| *a.max(b));
        let coils = self.coils.iter().flatten().map(|c| c.from.max(c.to));
        let caps = self.caps.iter().flatten().map(|c| c.from.max(c.to));
        let most = resistors.chain(coils).chain(caps).max().unwrap_or(0);
        1 + most.max(self.fed).max(self.heard)
    }

    /// What comes out of it at a pitch for one that goes in, with every
    /// core empty: how much, and how far round, as a real and an
    /// imaginary part. The circuit's own, with no sample in the way.
    pub fn at(&self, hz: f64) -> [f64; 2] {
        let w = TAU * hz;
        let n = self.points();
        let mut table = [[[0.0f64; 2]; POINTS + 1]; POINTS];
        let mut join = |a: usize, b: usize, y: [f64; 2]| {
            for (p, q) in [(a, b), (b, a)] {
                for part in 0..2 {
                    table[p][p][part] += y[part];
                    table[p][q][part] -= y[part];
                }
            }
        };
        for &(a, b, ohms) in &self.resistors[..self.count] {
            join(a, b, [1.0 / ohms, 0.0]);
        }
        join(self.fed, 0, [1.0 / self.source, 0.0]);
        for c in self.caps.iter().flatten() {
            join(c.from, c.to, [0.0, w * c.part]);
        }
        for c in self.coils.iter().flatten() {
            // What is beside it is beside its core and not its wire.
            let core = over(add(
                over([0.0, w * c.part.henries]),
                [1.0 / c.part.beside, 0.0],
            ));
            join(c.from, c.to, over(add(core, [c.part.ohms.max(WIRE), 0.0])));
        }
        table[self.fed][n][0] += 1.0 / self.source;
        // Gauss, from the last point down to the first.
        for p in 1..n {
            let one = over(table[p][p]);
            for q in 1..n {
                if q == p {
                    continue;
                }
                let by = times(table[q][p], one);
                for col in p..=n {
                    let off = times(by, table[p][col]);
                    table[q][col] = add(table[q][col], [-off[0], -off[1]]);
                }
            }
        }
        times(table[self.heard][n], over(table[self.heard][self.heard]))
    }
}

fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn times(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn over(a: [f64; 2]) -> [f64; 2] {
    let size = a[0] * a[0] + a[1] * a[1];
    [a[0] / size, -a[1] / size]
}

// A coil as it runs.
#[derive(Debug, Clone, Copy, Default)]
struct Filling {
    magnet: Magnet,
    // The flux that fills it, and the current that would if it stayed
    // as easy to magnetise as it is empty.
    fills: f64,
    current: f64,
    // The flux at the last sample, how far it came to get there and how
    // much further that was than the step before, in shares of what
    // fills it.
    flux: f64,
    step: f64,
    turn: f64,
    // The corners it has lately made in what is heard, squared.
    corners: f64,
    // What a corner of one in its current is in what is heard.
    heard: f64,
}

impl Filling {
    fn empty(&mut self) {
        self.magnet.reset();
        (self.flux, self.step, self.turn, self.corners) = (0.0, 0.0, 0.0, 0.0);
    }
}

// What a capacitor or a coil holds, a charge or a flux: `stands` is that
// now, `held` that and half a sample more at the pace it is going, and
// `half` how long half a sample is as this part counts it.
#[derive(Debug, Clone, Copy, Default)]
struct Store {
    held: f64,
    stands: f64,
    half: f64,
}

/// A wiring, run on a sound. In volts, or in whatever the sound is
/// counted in: a core's joules are then that squared.
#[derive(Debug, Clone, Copy)]
pub struct Circuit {
    rate: f64,
    wiring: Wiring,
    core: Core,
    // What is held in each place, coils' first; and which places have
    // something in them, packed.
    stores: [Store; STORES],
    places: [usize; STORES],
    count: usize,
    coils: usize,
    filling: [Filling; COILS],
    // All from here on is packed. The current a part puts in for each
    // unit it holds, and what it holds for each volt across it: a
    // coil's by half a sample of it.
    puts: [f64; STORES],
    takes: [f64; STORES],
    // What a current put in at each store's points puts across every
    // other, what the sound does, and the same of what is heard.
    table: [[f64; STORES]; STORES],
    from_sound: [f64; STORES],
    heard: [f64; STORES],
    straight: f64,
    // How far each core is filled by what each core takes.
    feels: [[f64; COILS]; COILS],
    keep: f64,
    // Capacitors that have just come in, which have yet to be charged.
    fresh: [bool; CAPS],
    any_fresh: bool,
}

impl Circuit {
    pub fn new(rate: f32, wiring: &Wiring, core: &Core) -> Self {
        let mut new = Self {
            rate: (rate as f64).max(1.0),
            wiring: *wiring,
            core: *core,
            stores: [Store::default(); STORES],
            places: [0; STORES],
            count: 0,
            coils: 0,
            filling: [Filling::default(); COILS],
            puts: [0.0; STORES],
            takes: [0.0; STORES],
            table: [[0.0; STORES]; STORES],
            from_sound: [0.0; STORES],
            heard: [0.0; STORES],
            straight: 0.0,
            feels: [[0.0; COILS]; COILS],
            keep: 0.0,
            fresh: [false; CAPS],
            any_fresh: false,
        };
        for coil in &mut new.filling {
            coil.magnet.cast(&core.metal);
        }
        new.work_out();
        new
    }

    pub fn reset(&mut self) {
        for store in &mut self.stores {
            (store.held, store.stands) = (0.0, 0.0);
        }
        self.filling.iter_mut().for_each(Filling::empty);
    }

    /// Wires it so from here on. What is in a place keeps the flux or
    /// the charge it has, as it would if a slider moved. A coil comes in
    /// empty, and a capacitor charged to what stands across it already,
    /// so that neither is heard to. It costs a microsecond or two: for
    /// something that moves, every other sample.
    pub fn wire(&mut self, wiring: &Wiring) {
        if self.wiring == *wiring {
            return;
        }
        for at in 0..COILS {
            if wiring.coils[at].is_none() {
                self.stores[at] = Store::default();
                self.filling[at].empty();
            }
        }
        for at in 0..CAPS {
            let there = wiring.caps[at].is_some();
            if !there {
                self.stores[COILS + at] = Store::default();
            }
            self.fresh[at] = there && (self.fresh[at] || self.wiring.caps[at].is_none());
        }
        self.any_fresh = self.fresh.contains(&true);
        self.wiring = *wiring;
        self.work_out();
    }

    /// Winds every coil on `core`. The flux in them stays.
    pub fn wind(&mut self, core: &Core) {
        if self.core == *core {
            return;
        }
        let was = self.core;
        self.core = *core;
        // Told in shares of what fills it, which is another flux now.
        let by = (was.joules / core.joules).sqrt();
        for coil in &mut self.filling {
            coil.magnet.cast(&core.metal);
            coil.flux *= by;
            coil.step *= by;
            coil.turn = 0.0;
        }
        self.work_out();
    }

    // Charges what has just come in to where it carries nothing.
    #[inline(never)]
    fn charge(&mut self, x: f64) {
        for _ in 0..4 {
            for k in self.coils..self.count {
                if !self.fresh[self.places[k] - COILS] {
                    continue;
                }
                let mut across = self.from_sound[k] * x;
                for j in (0..self.count).filter(|j| *j != k) {
                    let held = self.stores[self.places[j]].held;
                    across += self.table[j][k] * self.puts[j] * held;
                }
                // It puts in as much as it then takes.
                across /= 1.0 - self.table[k][k] * self.puts[k] * self.takes[k];
                let charge = self.takes[k] * across;
                let store = &mut self.stores[self.places[k]];
                (store.held, store.stands) = (charge, charge);
            }
        }
        (self.fresh, self.any_fresh) = ([false; CAPS], false);
    }

    // Half a sample as a part set right at `hz` counts it.
    fn half_at(&self, hz: f64) -> f64 {
        if hz <= 0.0 {
            return 0.5 / self.rate;
        }
        let hz = hz.min(0.45 * self.rate);
        (PI * hz / self.rate).tan() / (TAU * hz)
    }

    // Everything that does not change from sample to sample.
    fn work_out(&mut self) {
        self.keep = (-1.0 / (LATELY * self.rate)).exp();
        let wiring = self.wiring;
        let mut n = wiring.points();
        let mut table = [[0.0f64; POINTS]; POINTS];
        let mut join = |a: usize, b: usize, siemens: f64| {
            table[a][a] += siemens;
            table[b][b] += siemens;
            table[a][b] -= siemens;
            table[b][a] -= siemens;
        };
        for &(a, b, ohms) in &wiring.resistors[..wiring.count] {
            join(a, b, 1.0 / ohms);
        }
        join(wiring.fed, 0, 1.0 / wiring.source);
        let mut ends = [(0usize, 0usize); STORES];
        self.count = 0;
        for (at, coil) in wiring.coils.iter().enumerate() {
            let Some(coil) = coil else { continue };
            // Its wire is a resistor of its own, before its core.
            let inner = n;
            n += 1;
            let (henries, half) = (coil.part.henries, self.half_at(coil.hz));
            join(coil.from, inner, 1.0 / coil.part.ohms.max(WIRE));
            join(inner, coil.to, 1.0 / coil.part.beside + half / henries);
            let fills = self.core.fills_at(henries);
            let one = &mut self.filling[at];
            // As full of the same flux, if it is another coil now.
            if one.fills > 0.0 {
                one.flux *= one.fills / fills;
                one.step *= one.fills / fills;
                one.turn = 0.0;
            }
            (one.fills, one.current) = (fills, fills / henries);
            self.pack(at, half, -1.0 / henries, half);
            ends[self.count - 1] = (inner, coil.to);
        }
        self.coils = self.count;
        for (at, cap) in wiring.caps.iter().enumerate() {
            let Some(cap) = cap else { continue };
            let half = self.half_at(cap.hz);
            join(cap.from, cap.to, cap.part / half);
            self.pack(COILS + at, half, 1.0 / half, cap.part);
            ends[self.count - 1] = (cap.from, cap.to);
        }

        // The table as a triangle and what turns it back (Cholesky's):
        // it is made of resistors, so nothing in it can be nought.
        let mut over = [0.0f64; POINTS];
        for p in 1..n {
            for q in 1..=p {
                let (above, row) = table.split_at(p);
                let other = if q == p { &row[0] } else { &above[q] };
                let mut sum = row[0][q];
                for r in 1..q {
                    sum -= row[0][r] * other[r];
                }
                table[p][q] = match p == q {
                    true => {
                        over[p] = 1.0 / sum.max(1e-18).sqrt();
                        1.0 / over[p]
                    }
                    false => sum * over[q],
                };
            }
        }
        let solved = |from: usize, to: usize, much: f64| {
            let mut at = [0.0f64; POINTS];
            at[from] += much;
            at[to] -= much;
            for p in 1..n {
                for q in 1..p {
                    at[p] -= table[p][q] * at[q];
                }
                at[p] *= over[p];
            }
            for p in (1..n).rev() {
                at[p] *= over[p];
                for q in 1..p {
                    at[q] -= table[p][q] * at[p];
                }
            }
            at[0] = 0.0;
            at
        };
        let sound = solved(wiring.fed, 0, 1.0 / wiring.source);
        self.straight = sound[wiring.heard];
        for k in 0..self.count {
            let (from, to) = ends[k];
            self.from_sound[k] = sound[from] - sound[to];
            let put = solved(from, to, 1.0);
            self.heard[k] = put[wiring.heard];
            for j in 0..self.count {
                self.table[k][j] = put[ends[j].0] - put[ends[j].1];
            }
        }
        for k in 0..self.coils {
            let one = &self.filling[self.places[k]];
            let (current, fills) = (one.current, one.fills);
            for j in 0..self.coils {
                let other = self.filling[self.places[j]].current;
                self.feels[k][j] = self.takes[k] * self.table[j][k] * other / fills;
            }
            self.filling[self.places[k]].heard =
                current * self.heard[k] / self.straight * self.rate;
        }
    }

    // Puts what is in `place` next in the row. If it was counted by
    // another half, it holds the same and goes at the same pace.
    fn pack(&mut self, place: usize, half: f64, puts: f64, takes: f64) {
        let store = &mut self.stores[place];
        if store.half > 0.0 && store.half != half {
            store.held = store.stands + (store.held - store.stands) * half / store.half;
        }
        store.half = half;
        let k = self.count;
        (self.places[k], self.puts[k], self.takes[k]) = (place, puts, takes);
        self.count += 1;
    }

    /// One sample in, and what is heard of it.
    #[inline]
    pub fn next(&mut self, x: f64) -> f64 {
        if self.any_fresh {
            self.charge(x);
        }
        let count = self.count.min(STORES);
        let coils = self.coils.min(COILS);
        // What each part puts in, for what it holds.
        let (mut puts, mut held) = ([0.0f64; STORES], [0.0f64; STORES]);
        for k in 0..count {
            held[k] = self.stores[self.places[k]].held;
            puts[k] = held[k] * self.puts[k];
        }
        // What that puts across each coil, and so what its core takes
        // over what an empty one would.
        if coils > 0 && !self.core.is_empty() {
            let mut want = [0.0f64; COILS];
            for (j, want) in want.iter_mut().enumerate().take(coils) {
                let mut across = self.from_sound[j] * x;
                for k in 0..count {
                    across += self.table[j][k] * puts[k];
                }
                *want = held[j] + self.takes[j] * across;
            }
            let more = self.fill(&want);
            for k in 0..coils {
                puts[k] -= more[k];
            }
        }
        let mut across = [0.0f64; STORES];
        let mut out = self.straight * x;
        for k in 0..count {
            out += self.heard[k] * puts[k];
            across[k] = self.from_sound[k] * x;
        }
        for k in 0..count {
            let (row, put) = (&self.table[k], puts[k]);
            for (across, by) in across[..count].iter_mut().zip(row) {
                *across += by * put;
            }
        }
        for k in 0..count {
            let store = &mut self.stores[self.places[k]];
            let took = self.takes[k] * across[k];
            // A coil's is what its flux moved by, a capacitor's is all
            // its charge.
            store.stands = if k < coils { held[k] + took } else { took };
            store.held = 2.0 * store.stands - held[k];
        }
        match out.is_finite() {
            true => out,
            false => {
                self.reset();
                0.0
            }
        }
    }

    // What the cores take over what empty ones would, in amperes, where
    // `want` is the flux each would have if they took nothing more.
    // Newton's way, all the coils at once, from where each was going.
    #[inline]
    fn fill(&mut self, want: &[f64; COILS]) -> [f64; COILS] {
        let coils = self.coils.min(COILS);
        let metal = self.core.metal;
        let (mut shares, mut flux) = ([0.0f64; COILS], [0.0f64; COILS]);
        for k in 0..coils {
            let one = &self.filling[self.places[k]];
            shares[k] = want[k] / one.fills;
            flux[k] = one.flux + one.step + one.turn;
        }
        for _ in 0..24 {
            let mut takes = [0.0f64; COILS];
            let mut rows = [[0.0f64; COILS + 1]; COILS];
            for j in 0..coils {
                let slope;
                (takes[j], slope) = self.filling[self.places[j]].magnet.takes(&metal, flux[j]);
                for k in 0..coils {
                    rows[k][j] = self.feels[k][j] * slope;
                }
            }
            for k in 0..coils {
                let mut off = flux[k] - shares[k];
                for j in 0..coils {
                    off += self.feels[k][j] * takes[j];
                }
                rows[k][k] += 1.0;
                rows[k][COILS] = off;
            }
            for p in 0..coils {
                let one = 1.0 / rows[p][p];
                let above = rows[p];
                for row in &mut rows[p + 1..coils] {
                    let by = row[p] * one;
                    for col in p + 1..=COILS {
                        row[col] -= by * above[col];
                    }
                }
            }
            let mut furthest = 0.0f64;
            for p in (0..coils).rev() {
                let mut by = rows[p][COILS];
                for q in p + 1..coils {
                    by -= rows[p][q] * rows[q][COILS];
                }
                by /= rows[p][p];
                rows[p][COILS] = by;
                flux[p] -= by;
                furthest = furthest.max(by.abs());
            }
            if furthest < NEAR {
                break;
            }
        }
        let mut more = [0.0f64; COILS];
        for k in 0..coils {
            let one = &mut self.filling[self.places[k]];
            let (took, weighs) = one.magnet.goes(&metal, flux[k]);
            let step = flux[k] - one.flux;
            (one.turn, one.step) = (step - one.step, step);
            one.flux = flux[k];
            let corner = one.step * one.heard;
            one.corners = one.corners * self.keep + weighs * corner * corner / LATELY;
            if one.corners < 1e-25 {
                one.corners = 0.0;
            }
            more[k] = took * one.current;
        }
        more
    }

    /// How full the core in place `at` is, with one where it is as full
    /// as its metal goes: less than nought one way, more the other.
    pub fn full(&self, at: usize) -> f64 {
        self.filling.get(at).map_or(0.0, |coil| coil.flux)
    }

    /// How full the core in place `at` would stay if the sound stopped
    /// here: how far the sound has left it magnetised.
    pub fn left(&self, at: usize) -> f64 {
        self.filling
            .get(at)
            .map_or(0.0, |coil| coil.magnet.left(&self.core.metal))
    }

    /// The furthest any core stood up its curve at the last sample, and
    /// the corners they have all lately made in what is heard, for
    /// `Need`.
    #[inline]
    pub fn reach(&self) -> Reach {
        let mut all = Reach::default();
        for k in 0..self.coils {
            let coil = &self.filling[self.places[k]];
            all = all.with(Reach {
                up: self.core.metal.reach(coil.flux),
                corners: coil.corners,
                ..Reach::default()
            });
        }
        all
    }
}

impl Bend for Circuit {
    // The fluxes and the charges are the sound's own, and stay.
    fn retune(&mut self, rate: f32) {
        let was = self.rate;
        self.rate = (rate as f64).max(1.0);
        for coil in &mut self.filling {
            coil.step *= was / self.rate;
            coil.turn = 0.0;
        }
        self.work_out();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arm, Node, arms_at};

    const EMPTY: Core = Core {
        metal: Metal {
            full: 1.0,
            knee: 1.0,
            sharp: 2,
            gives: 0.0,
            within: 0.1,
            tesla: 1.0,
        },
        joules: 1.0,
    };
    const DUST: Core = Core {
        metal: Metal {
            full: 125.0,
            knee: 1.2,
            sharp: 2,
            gives: 0.2,
            within: 0.2,
            tesla: 0.75,
        },
        joules: 0.004,
    };
    const RATE: f64 = 192_000.0;

    fn wound(henries: f64, ohms: f64) -> Wound {
        Wound {
            henries,
            ohms,
            beside: f64::INFINITY,
        }
    }

    // Two coils and two capacitors, no two of which share both points.
    fn ladder() -> Wiring {
        Wiring::new(1, 600.0, 4)
            .resistor(1, 2, 560.0)
            .resistor(2, 4, 560.0)
            .resistor(4, 0, 600.0)
            .resistor(2, 5, 150.0)
            .coil(0, 1, 3, wound(0.032, 6.6), 0.0)
            .cap(0, 3, 4, 0.088e-6, 0.0)
            .coil(1, 5, 0, wound(0.028, 6.6), 0.0)
            .cap(1, 5, 0, 0.087e-6, 0.0)
    }

    // How loud, and how far round, a tone comes through once it stands.
    fn tone(circuit: &mut Circuit, rate: f64, hz: f64, level: f64) -> [f64; 2] {
        let n = (rate / hz).round() * 40.0;
        let hz = rate * 40.0 / n;
        let mut sums = [0.0; 2];
        for i in 0..5 * n as usize {
            let at = TAU * hz * i as f64 / rate;
            let y = circuit.next(level * at.sin());
            if i >= 4 * n as usize {
                sums[0] += 2.0 / n * y * at.sin() / level;
                sums[1] += 2.0 / n * y * at.cos() / level;
            }
        }
        sums
    }

    #[test]
    fn a_coil_and_its_capacitor_ring_where_they_should() {
        // The one circuit whose answer is known by heart: a coil, a
        // capacitor and a resistor in a row.
        let row = Wiring::new(1, 100.0, 3)
            .coil(0, 1, 2, wound(0.1, 0.0), 0.0)
            .cap(0, 2, 3, 1e-6, 0.0)
            .resistor(3, 0, 100.0);
        let hz = 1.0 / (TAU * (0.1f64 * 1e-6).sqrt());
        let [re, im] = row.at(hz);
        assert!((re - 0.5).abs() < 1e-5 && im.abs() < 1e-3, "{re} {im}");
        for hz in [100.0, 400.0, 900.0, 5000.0] {
            let w = TAU * hz;
            let x = w * 0.1 - 1.0 / (w * 1e-6);
            let size = 200.0 * 200.0 + x * x;
            let [re, im] = row.at(hz);
            assert!((re - 100.0 * 200.0 / size).abs() < 1e-5);
            assert!((im + 100.0 * x / size).abs() < 1e-5);
        }
    }

    #[test]
    fn a_tone_comes_through_as_the_wiring_says() {
        let wiring = ladder();
        for hz in [60.0, 700.0, 2500.0, 3000.0, 9000.0] {
            let mut circuit = Circuit::new(RATE as f32, &wiring, &EMPTY);
            let [s, c] = tone(&mut circuit, RATE, hz, 1.0);
            let near = RATE * 40.0 / ((RATE / hz).round() * 40.0);
            let [re, im] = wiring.at(near);
            let off = (s - re).hypot(c - im) / re.hypot(im);
            assert!(off < 0.02, "{hz}: {s} {c}, {re} {im}");
        }
    }

    #[test]
    fn set_right_at_its_pitch_a_band_is_right_there_at_the_plain_rate() {
        let at = |hz: f64| {
            Wiring::new(1, 100.0, 2)
                .resistor(1, 2, 1000.0)
                .resistor(2, 0, 1000.0)
                .coil(0, 2, 3, wound(6.1e-3, 2.0), hz)
                .cap(0, 3, 0, 0.0184e-6, hz)
        };
        let own = 1.0 / (TAU * (6.1e-3f64 * 0.0184e-6).sqrt());
        let deep = |wiring: &Wiring| {
            let mut circuit = Circuit::new(48_000.0, wiring, &EMPTY);
            let n = 48_000;
            let mut sums = [0.0; 2];
            for i in 0..2 * n {
                let at = TAU * own * i as f64 / 48_000.0;
                let y = circuit.next(at.sin());
                if i >= n {
                    sums[0] += y * at.sin();
                    sums[1] += y * at.cos();
                }
            }
            sums[0].hypot(sums[1]) * 2.0 / n as f64
        };
        let [re, im] = at(own).at(own);
        let want = re.hypot(im);
        assert!((deep(&at(own)) / want - 1.0).abs() < 0.01);
        assert!(deep(&at(0.0)) > 3.0 * want);
    }

    #[test]
    fn bands_off_one_point_are_the_kits_arms() {
        // The same circuit worked by a quite different set of sums.
        let node = Node {
            fed: 3300.0,
            loaded: 513.8,
        };
        let arm = Arm {
            ohms: 200.0,
            henries: 0.19,
            farads: 0.1e-6,
            from: 1.0,
        };
        let wiring = Wiring::new(1, 0.001, 2)
            .resistor(1, 2, node.fed)
            .resistor(2, 0, node.loaded)
            .resistor(1, 3, arm.ohms)
            .coil(0, 3, 4, wound(arm.henries, 0.0), 0.0)
            .cap(0, 4, 2, arm.farads, 0.0);
        for hz in [100.0, 900.0, 1155.0, 1400.0, 8000.0] {
            let ([a, b], [c, d]) = (arms_at(&node, &[arm], hz), wiring.at(hz));
            let flat = node.flat();
            assert!((a * flat - c).abs() < 1e-4 && (b * flat - d).abs() < 1e-4);
        }
    }

    #[test]
    fn played_quietly_a_core_is_not_there() {
        let wiring = ladder();
        let mut plain = Circuit::new(RATE as f32, &wiring, &EMPTY);
        let mut cored = Circuit::new(RATE as f32, &wiring, &DUST);
        let (mut off, mut all) = (0.0f64, 0.0f64);
        for i in 0..96_000 {
            let t = TAU * i as f64 / RATE;
            let x = 1e-4 * ((1000.0 * t).sin() + (3000.0 * t).sin());
            let (a, b) = (plain.next(x), cored.next(x));
            off += (a - b) * (a - b);
            all += a * a;
        }
        assert!((off / all).sqrt() < 1e-4, "{}", (off / all).sqrt());
    }

    // A coil across a source, which a low note fills.
    fn choke(core: &Core) -> Circuit {
        let wiring =
            Wiring::new(1, 600.0, 1)
                .resistor(1, 0, 600.0)
                .coil(0, 1, 0, wound(1.3, 233.0), 0.0);
        Circuit::new(RATE as f32, &wiring, core)
    }

    #[test]
    fn a_filled_core_is_solved_for_and_not_guessed_at() {
        // At every sample the voltages round the loop come to nought and
        // the current is the one the core takes for its flux: checked
        // by another copy of the core, told the same fluxes.
        let mut circuit = choke(&DUST);
        let mut magnet = Magnet::new(&DUST.metal);
        let fills = DUST.fills_at(1.3);
        let (mut was, mut most) = ((0.0, 0.0), 0.0f64);
        for i in 0..40_000 {
            let x = 500.0 * (TAU * 40.0 * i as f64 / RATE).sin();
            let heard = circuit.next(x);
            let flux = circuit.full(0);
            most = most.max(flux.abs());
            let took = (flux + magnet.takes(&DUST.metal, flux).0) * fills / 1.3;
            magnet.goes(&DUST.metal, flux);
            // What is across the two halves of its divider.
            let inner = heard - 233.0 * took;
            let all = (x - heard) / 600.0 - heard / 600.0 - took;
            assert!(all.abs() < 1e-9, "sample {i}: {all}");
            let moved = (flux * fills - was.0) * RATE;
            let mean = 0.5 * (inner + was.1);
            assert!((moved - mean).abs() < 1e-5 * (1.0 + mean.abs()), "{i}");
            was = (flux * fills, inner);
        }
        // Where it takes five times and more what an empty core would.
        let (_, slope) = Magnet::new(&DUST.metal).takes(&DUST.metal, most);
        assert!(slope > 5.0, "it was filled: {most}, {slope}");
    }

    #[test]
    fn a_loud_note_stopped_leaves_the_core_off_its_middle() {
        let mut circuit = choke(&DUST);
        for i in 0..RATE as usize / 40 / 4 {
            circuit.next(60.0 * (TAU * 40.0 * i as f64 / RATE).sin());
        }
        for _ in 0..RATE as usize / 2 {
            circuit.next(0.0);
        }
        let stays = circuit.full(0);
        assert!(stays > 0.01, "{stays}");
        assert!((stays - circuit.left(0)).abs() < 1e-3);
        circuit.reset();
        assert_eq!(circuit.left(0), 0.0);
    }

    #[test]
    fn nothing_it_is_given_or_wired_to_makes_it_run_away() {
        // Loud noise into it while it is wired another way every few
        // samples, and then silence: what is left in it dies away.
        let steel = Core {
            metal: Metal {
                full: 500.0,
                knee: 0.8,
                sharp: 3,
                gives: 0.8,
                within: 0.5,
                tesla: 1.0,
            },
            joules: 1e-4,
        };
        let mut circuit = Circuit::new(48_000.0, &ladder(), &steel);
        let mut seed = 1u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed as f64 / u32::MAX as f64 - 0.5
        };
        let mut most = 0.0f64;
        for i in 0..200_000 {
            if i % 16 == 0 {
                let ohms = 10f64.powf(2.0 + 4.0 * noise());
                circuit.wire(&ladder().resistor(1, 3, ohms));
            }
            if i % 5000 == 0 {
                circuit.retune(if i % 10_000 == 0 { 48_000.0 } else { 384_000.0 });
            }
            most = most.max(circuit.next(200.0 * noise()).abs());
        }
        assert!(most < 400.0, "{most}");
        for _ in 0..400_000 {
            circuit.next(0.0);
        }
        assert!(circuit.next(0.0).abs() < 1e-6);
    }

    #[test]
    fn what_it_holds_goes_over_to_another_rate() {
        let wiring = ladder();
        let mut circuit = Circuit::new(96_000.0, &wiring, &DUST);
        let tone = |t: f64| 3.0 * (TAU * 500.0 * t).sin();
        let mut last = [0.0; 3];
        for i in 0..9600 {
            last = [last[1], last[2], circuit.next(tone(i as f64 / 96_000.0))];
        }
        circuit.retune(192_000.0);
        let first = circuit.next(tone(9600.0 / 96_000.0 - 1.0 / 192_000.0));
        let next = circuit.next(tone(9600.0 / 96_000.0));
        let guess = 3.0 * last[2] - 3.0 * last[1] + last[0];
        let step = (last[2] - last[1]).abs();
        assert!((next - guess).abs() < 0.02 * step, "{next}, {guess}");
        assert!((first - 0.5 * (last[2] + next)).abs() < 0.02 * step);
    }

    #[test]
    fn a_capacitor_brought_in_is_not_heard_to_come() {
        // It stands off a loud steady level through a resistor: empty,
        // it would pull what is heard down by a tenth.
        let bare = Wiring::new(1, 600.0, 1).resistor(1, 0, 600.0);
        let more = bare
            .resistor(1, 2, 2700.0)
            .cap(0, 2, 0, 1e-6, 0.0)
            .resistor(1, 3, 5000.0)
            .cap(1, 3, 0, 1e-7, 0.0);
        let mut circuit = Circuit::new(RATE as f32, &bare, &DUST);
        for _ in 0..100 {
            circuit.next(1.0);
        }
        circuit.wire(&more);
        for _ in 0..100 {
            let stands = circuit.next(1.0);
            assert!((stands - 0.5).abs() < 1e-6, "{stands}");
        }
    }

    #[test]
    fn a_place_left_out_is_not_there() {
        let mut circuit = Circuit::new(RATE as f32, &ladder(), &DUST);
        for i in 0..1000 {
            circuit.next((i as f64 * 0.1).sin());
        }
        let bare = Wiring::new(1, 600.0, 1).resistor(1, 0, 600.0);
        circuit.wire(&bare);
        assert!((circuit.next(1.0) - 0.5).abs() < 1e-12);
        assert_eq!(circuit.full(0), 0.0);
        assert_eq!(circuit.reach(), Reach::default());
    }
}
