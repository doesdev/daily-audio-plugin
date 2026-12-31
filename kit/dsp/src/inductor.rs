//! A resonant band built round an inductor that can be leaned on, as
//! the kit's transformer can (`docs/tone.md`). An equaliser of coils
//! and capacitors lifts or cuts round a pitch because a coil and a
//! capacitor ring there; and a coil is wound on a core, which fills.
//! As the flux in it rises its inductance falls, so the pitch the
//! band rings at moves up, the band widens, and what passes through
//! it is bent, the same both ways, which is odd harmonics.
//!
//! The band is the kit's state variable filter with its first sum
//! kept as the flux in the coil and not the current through it: the
//! flux and the capacitor's charge are what the circuit truly
//! remembers, and with those kept a coil whose inductance moves
//! every sample is still a coil, which gives back no more than it
//! was given. The current is the flux times how hard the core is to
//! magnetise there (after Moro and McPherson, "Approximating
//! Non-Linear Inductors Using Time-Variant Linear Filters", DAFx-15:
//! a filter that is linear at each sample and set again for the
//! next), found by going round twice a sample.
//!
//! Three levers, the transformer's own: `drive` is how hard the coil
//! is pushed, `size` the pitch a full level fills it at (a coil for a
//! low band is a large one, and a band set under its size fills
//! sooner), and `iron` what it is wound on, from nickel, which holds
//! straight and then gives way at once and loses little, to steel,
//! which bends early and gently and damps the ring as it fills.
//! Steel also remembers: its magnetisation follows the flux only once
//! the flux has moved far enough either way (the transformer's own
//! lag). Inside that play the core is stiff, and past it the core
//! gives, so a steel coil's inductance rises with level before it
//! falls, and the band leans down a little before it moves up; and
//! what the lag holds back opposes the flux whichever way it is
//! going, which is a loss.
//!
//! A band is a bell, or a shelf either way: the coil and capacitor of
//! a passive shelf are the same two, with the sound taken off them
//! differently.
//!
//! It bends the sound, so a plugin runs it through the kit's
//! oversampler (`docs/quality.md`).

use crate::{Breaking, Breaks, Coupling, Lag, Reach};
use std::f64::consts::PI;

/// How the coil is set. `size` is in hertz; the rest 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoilShape {
    pub drive: f32,
    pub size: f32,
    pub iron: f32,
}

impl Default for CoilShape {
    fn default() -> Self {
        Self {
            drive: 0.0,
            size: 100.0,
            iron: 0.0,
        }
    }
}

/// What the band is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CoilKind {
    /// Lifts or cuts round a pitch.
    #[default]
    Bell,
    /// Lifts or cuts everything under a pitch.
    LowShelf,
    /// Lifts or cuts everything over a pitch.
    HighShelf,
}

/// The band the coil makes: at `hz`, lifting or cutting by
/// `gain_db`, as narrow as `q` (for a shelf, how much it rings at
/// its corner).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoilBand {
    pub kind: CoilKind,
    pub hz: f32,
    pub gain_db: f32,
    pub q: f32,
}

impl Default for CoilBand {
    fn default() -> Self {
        Self {
            kind: CoilKind::Bell,
            hz: 1000.0,
            gain_db: 0.0,
            q: std::f32::consts::FRAC_1_SQRT_2,
        }
    }
}

/// The narrowest a band can be. An equaliser's bands stop far under
/// it; a coil and a capacitor struck and left to ring, as an
/// instrument's are, need this much to ring for seconds at a few
/// kilohertz, as a struck bar does.
pub const MOST_Q: f64 = 4000.0;

/// How much of its inductance a coil keeps when its core is full:
/// what the winding has with no core to help it.
pub const COIL_FLOOR: f32 = 0.15;
// The most a full drive pushes: a full-scale note at the coil's size
// is this many times the flux the core starts to give way at.
const MOST_PUSH: f64 = 4.0;
// How far under its size a band can be set and still be pushed
// harder for it.
const MOST_UNDER: f64 = 8.0;
// How much steel, full, adds to what damps the ring.
pub(crate) const STEEL_LOSS: f64 = 0.6;
// Steel's lag: how far the flux moves before the core follows, as a
// share of the flux the core starts to give way at, and how much
// stiffer the core is inside that play.
pub(crate) const LAG: f64 = 0.12;
pub(crate) const STIFF: f64 = 0.5;

/// How full the core is at a flux, 0 to 1: `u` is the flux against
/// where the core starts to give way. Nickel holds and then goes;
/// steel goes early and gently.
pub fn coil_fill(u: f32, iron: f32) -> f32 {
    filled(u as f64, iron.clamp(0.0, 1.0) as f64) as f32
}

#[inline]
pub(crate) fn filled(u: f64, iron: f64) -> f64 {
    // Nickel is `u4 / (1 + u4)` and steel `u2 / (1 + u2)`, over one
    // division and not two: a loop round several cores does little else.
    let (u2, u4) = (u * u, u * u * u * u);
    let (one, other) = (1.0 + u4, 1.0 + u2);
    (u4 * other * (1.0 - iron) + u2 * one * iron) / (one * other)
}

/// How hard a coil set as `coil` is pushed by a band at `hz`: a
/// flux of one at this push stands at the point the core starts to
/// give way (`reach`). It is what a plugin needs to know before the
/// sound comes, such as the oversampling rate the hardest note it
/// could play would want.
pub fn coil_push(coil: &CoilShape, hz: f64) -> f64 {
    let drive = coil.drive.clamp(0.0, 1.0) as f64;
    let under = (coil.size.max(1.0) as f64 / hz.max(1.0)).clamp(1.0 / MOST_UNDER, MOST_UNDER);
    MOST_PUSH * drive * drive * under
}

#[derive(Debug, Clone, Copy)]
pub struct Inductor {
    rate: f64,
    // The band: how fast, how damped, and how much of the ring is
    // added to the sound.
    g: f64,
    k: f64,
    lift: f64,
    // How much of the sound itself, and of what is on the capacitor,
    // goes out: a bell is the sound and the ring, a shelf all three.
    through: f64,
    low: f64,
    // The coil: how hard it is pushed, what it is wound on.
    push: f64,
    iron: f32,
    // Whether what the band adds is taken off a second winding.
    tapped: bool,
    // What keeps a shelf, and that winding, from leaving the sound
    // standing off nought.
    coupling: Coupling,
    // What the circuit remembers: the flux in the coil and the
    // charge on the capacitor, each as the filter's sum.
    flux: f64,
    charge: f64,
    // How full the core was at the last sample.
    full: f64,
    // Where steel's magnetisation has got to, lagging the flux, and
    // where that put it at the last sample.
    steel: Lag,
    lag: f64,
    // The flux as it stood at the last sample, and how far up its
    // curve the core stood, with whatever was beside it.
    at: f64,
    reach: f64,
    // The corners that has lately made in the sound.
    breaks: Breaks,
    // The band and the coil as last set, to be set again at
    // another rate.
    band: CoilBand,
    coil: CoilShape,
}

impl Inductor {
    pub fn new(rate: f32) -> Self {
        let mut made = Self {
            rate: (rate as f64).max(1.0),
            g: 0.0,
            k: 1.0,
            lift: 0.0,
            through: 1.0,
            low: 0.0,
            push: 0.0,
            iron: 0.0,
            tapped: false,
            coupling: Coupling::new(rate),
            flux: 0.0,
            charge: 0.0,
            full: 0.0,
            steel: Lag::default(),
            lag: 0.0,
            at: 0.0,
            reach: 0.0,
            breaks: Breaks::new(rate, Breaking::Corners),
            band: CoilBand::default(),
            coil: CoilShape::default(),
        };
        made.set(&CoilBand::default(), &CoilShape::default());
        made
    }

    pub fn reset(&mut self) {
        self.flux = 0.0;
        self.charge = 0.0;
        self.full = 0.0;
        self.steel = Lag::default();
        self.lag = 0.0;
        self.at = 0.0;
        self.reach = 0.0;
        self.breaks.reset();
        self.coupling.reset();
    }

    /// Whether what the band adds to the sound, or takes from it, is
    /// taken off a second winding on the core instead of from the
    /// coil's own circuit. A winding gives what the core passes to
    /// it, and a core passes less the fuller it is: all of it empty,
    /// and no more than a winding in air would get (`COIL_FLOOR`)
    /// when full. So a tapped band gives way as the core fills, where
    /// a plain one stays as tall and only moves. Quiet, the two are
    /// the same band to the sample. How much is passed moves within
    /// each swing, which would leave a lopsided sound standing off
    /// nought; no winding passes a steady level, so that is taken off
    /// (`Coupling`).
    pub fn tapped(&mut self, tapped: bool) {
        self.tapped = tapped;
    }

    /// Sets the band and the coil. Cheap enough for every sample.
    pub fn set(&mut self, band: &CoilBand, coil: &CoilShape) {
        (self.band, self.coil) = (*band, *coil);
        let hz = (band.hz as f64).clamp(10.0, 0.45 * self.rate);
        let amp = 10f64.powf(band.gain_db.clamp(-30.0, 30.0) as f64 / 40.0);
        let q = (band.q as f64).clamp(0.1, MOST_Q);
        let g = (PI * hz / self.rate).tan();
        // The kit's filter's own three (after Simper): a shelf moves
        // its corner by the root of its gain so that its middle
        // stays at the pitch asked for.
        (self.g, self.k, self.through, self.lift, self.low) = match band.kind {
            CoilKind::Bell => {
                let k = 1.0 / (q * amp);
                (g, k, 1.0, k * (amp * amp - 1.0), 0.0)
            }
            CoilKind::LowShelf => {
                let k = 1.0 / q;
                (g / amp.sqrt(), k, 1.0, k * (amp - 1.0), amp * amp - 1.0)
            }
            CoilKind::HighShelf => {
                let k = 1.0 / q;
                let lift = k * (1.0 - amp) * amp;
                (g * amp.sqrt(), k, amp * amp, lift, 1.0 - amp * amp)
            }
        };
        if !self.tapped && self.low == 0.0 {
            // Not run on a bell: a shelf made of one starts afresh.
            self.coupling.reset();
        }
        self.push = coil_push(coil, hz);
        self.iron = coil.iron.clamp(0.0, 1.0);
        if self.iron <= 0.0 {
            // Nickel makes none, and is not held to what steel did.
            self.breaks.reset();
        }
    }

    // How full the core is at a flux, with `beside` already in it
    // from other windings and `around` filling it either way alike.
    #[inline]
    fn fill(&self, flux: f64, beside: f64, around: f64) -> f64 {
        filled(self.stands(flux, beside, around), self.iron as f64)
    }

    // How far up its curve the core stands. With nothing around it, as
    // it nearly always is, that is a length already, and `hypot` is a
    // call out to the system's library.
    #[inline]
    fn stands(&self, flux: f64, beside: f64, around: f64) -> f64 {
        let swings = flux * self.push + beside;
        match around == 0.0 {
            true => swings.abs(),
            false => swings.hypot(around),
        }
    }

    /// One sample through the band.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        self.next_beside(x, 0.0)
    }

    /// How far this coil's own sound has pushed its core, after the
    /// last sample: its flux against where the core starts to give
    /// way, either way round. What another winding on the same core
    /// would feel of it.
    #[inline]
    pub fn felt(&self) -> f32 {
        (self.at * self.push) as f32
    }

    /// One sample through the band with `beside` already in the
    /// core: the flux of other windings on it (their `felt`), which
    /// fills the core as this coil's own does and is not otherwise
    /// heard here. A core filled from beside is harder to magnetise,
    /// never easier, so the band stays a coil whatever is beside it.
    #[inline]
    pub fn next_beside(&mut self, x: f32, beside: f32) -> f32 {
        self.step(x as f64, beside as f64, 0.0)
    }

    /// One sample through the band with the core filled `around` it:
    /// how far other coils' swings have lately filled it, on the same
    /// scale as `felt`, which fills it as this coil's own flux does
    /// but leans it neither way. Where `next_beside` adds another
    /// winding's flux as it swings, this takes how much there is of
    /// it, eased: struck coils left to ring on one core would pump
    /// one another by the swing of their fluxes, as a swing pumped at
    /// twice its pitch grows, and a fill that moves no faster than
    /// the others' rings never does. With nothing around it, it is
    /// `next` to the sample.
    #[inline]
    pub fn next_among(&mut self, x: f32, around: f32) -> f32 {
        self.step(x as f64, 0.0, (around as f64).abs())
    }

    #[inline]
    fn step(&mut self, x: f64, beside: f64, around: f64) -> f32 {
        let (g, floor) = (self.g, COIL_FLOOR as f64);
        // Steel's play, in flux, and how stiff the core is inside it.
        // Nickel has neither. With no drive the play is without end
        // and the stiffness is all there is, so it is taken out
        // again and the band is the plain one.
        let iron = self.iron as f64;
        let stiff = STIFF * iron;
        let play = LAG * iron / self.push.max(1e-9);
        // Twice round: the core as full as it last was gives a flux,
        // and that flux says how full the core is and where its
        // magnetisation has been dragged to.
        let mut full = self.full;
        let mut lag = self.lag;
        // What the lag holds back of the current.
        // Each step here waits on the last, so a division is what costs.
        let eased = 1.0 / (1.0 + stiff);
        let mut back = stiff * lag * eased;
        let mut flux = 0.0;
        let mut current = 0.0;
        for settled in [false, true] {
            // How hard the core is to magnetise: once at rest, and
            // one over the floor when full. The current is the flux
            // times that, and what the lag holds back, which opposes
            // the flux whichever way it goes. Steel's losses damp
            // the ring as it fills.
            let hard = (1.0 + (1.0 / floor - 1.0) * full + stiff) * eased;
            let held = -back;
            let k = self.k + STEEL_LOSS * iron * full;
            let over = 1.0 / (1.0 + g * hard * (k + g));
            flux = (g * (x - self.charge - (k + g) * held) + self.flux) * over;
            if iron > 0.0 {
                // Where it let go between the samples is only looked for
                // once, and is dear. What that moves the lag by is then
                // felt by the flux as well: left out, a coil in a high
                // band folds 15 dB more.
                let was = lag;
                lag = match settled {
                    true => self.steel.bounded(self.at, flux, play),
                    false => self.steel.about(flux, play),
                };
                flux += g * (k + g) * stiff * eased * (lag - was) * over;
            }
            full = self.fill(flux, beside, around);
            back = stiff * lag * eased;
            current = hard * flux - back;
        }
        let across = g * current + self.charge;
        // The voltage that moves the flux, which never stands off
        // nought for long: the flux would run away.
        let moves = (flux - self.flux) / g;
        self.flux = 2.0 * flux - self.flux;
        self.charge = 2.0 * across - self.charge;
        self.full = full;
        if iron > 0.0 {
            self.breaks.ease();
            if let Some((corner, bend)) = self.steel.broke() {
                // The lag has let go, and is off as fast as the flux
                // moves: a corner in the current, and so in the sound.
                // Counted twice over, for what the ring adds to it: a
                // high band under a busy sound folds more than the
                // corner alone, by as much as that or a little over.
                let sound = self.lift.abs() + self.low.abs() * g;
                let heard = 2.0 * sound * stiff / (1.0 + stiff) * self.rate;
                let steep = heard * self.rate;
                self.breaks
                    .add(corner * heard * heard, bend * steep * steep);
            }
        }
        self.lag = lag;
        self.at = flux;
        self.reach = self.stands(flux, beside, around);
        let plain = self.through * x + self.lift * current + self.low * across;
        // A bell is never taken off the capacitor, and stands on nought
        // by itself. What a shelf leaves standing is taken off, and so
        // is what a second winding does.
        let out = match self.tapped || self.low != 0.0 {
            true => {
                let lift = plain - x;
                // Through a second winding what the band adds comes by
                // way of the core, which passes less of it the fuller
                // it is, down to what a winding in air would get.
                let passed = match self.tapped {
                    true => lift / (1.0 + (1.0 / floor - 1.0) * full),
                    false => lift,
                };
                // Steel's losses move with the swing too, and leave an
                // offset on the capacitor. What the lift would be with
                // none is what the sound itself put there.
                let clean = x - moves - self.k * current;
                let came = lift + self.low * (clean - across);
                x + passed - self.coupling.standing(came, passed)
            }
            false => plain,
        };
        match out.is_finite() {
            true => out as f32,
            false => {
                self.reset();
                0.0
            }
        }
    }

    /// How full the core is now, 0 to 1, for a meter.
    pub fn full(&self) -> f32 {
        self.full as f32
    }

    /// How far up its curve the core stood at the last sample, with
    /// whatever was beside it: one is where it starts to give way.
    /// And the corners steel's lag has lately made. For `Need`, which
    /// works out the rate a bend wants.
    #[inline]
    pub fn reach(&self) -> Reach {
        self.breaks.reach(self.reach as f32)
    }
}

impl crate::Bend for Inductor {
    // The band is set again for the new rate; the flux and the
    // charge are the sound's own and stay.
    fn retune(&mut self, rate: f32) {
        let rate_was = self.rate;
        self.rate = (rate as f64).max(1.0);
        self.steel.retune(rate_was / self.rate);
        self.coupling.retune(rate);
        self.breaks.retune(rate);
        let (band, coil) = (self.band, self.coil);
        self.set(&band, &coil);
    }
}

/// Several bands wound on one core. No passive equaliser is built
/// this way: each of its bands has a coil of its own, and they lean
/// on one another only through the circuit they share. Here they
/// share the iron. Each band's flux fills the core for all of them,
/// so a loud low note under one band makes every other band harder
/// to magnetise for as long as it sounds: their pitches move up and
/// they widen in time with it. `share` is how much: at nought each
/// band has a core of its own and this is the bands in a row, and at
/// one they are all on the same core.
///
/// The bands are in a row, each working on what the last gave, and
/// each feels the others' flux as it stood a sample ago.
#[derive(Debug, Clone, Copy)]
pub struct Coils<const N: usize> {
    bands: [Inductor; N],
    // Which bands are there at all.
    on: [bool; N],
    share: f32,
}

impl<const N: usize> Coils<N> {
    pub fn new(rate: f32) -> Self {
        Self {
            bands: [Inductor::new(rate); N],
            on: [true; N],
            share: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.bands.iter_mut().for_each(Inductor::reset);
    }

    /// Sets band `index` and the coil it is.
    pub fn set(&mut self, index: usize, band: &CoilBand, coil: &CoilShape) {
        if let Some(one) = self.bands.get_mut(index) {
            one.set(band, coil);
        }
    }

    /// How much of one core the bands share, 0 to 1.
    pub fn share(&mut self, share: f32) {
        self.share = share.clamp(0.0, 1.0);
    }

    /// Whether band `index` is there at all. Off, it has no part in
    /// the sound and none in the core: the others are exactly what
    /// they would be with that band never wound. It comes back empty.
    pub fn on(&mut self, index: usize, on: bool) {
        if let (Some(is), Some(band)) = (self.on.get_mut(index), self.bands.get_mut(index)) {
            if *is && !on {
                band.reset();
            }
            *is = on;
        }
    }

    /// Whether band `index` is taken off a second winding
    /// (`Inductor::tapped`): it gives way as the core fills.
    pub fn tapped(&mut self, index: usize, tapped: bool) {
        if let Some(band) = self.bands.get_mut(index) {
            band.tapped(tapped);
        }
    }

    /// One sample through every band in turn.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        self.next_beside(x, 0.0)
    }

    /// One sample through every band in turn with `beside` already
    /// in the core they are on: the flux of a winding that is not a
    /// band (a `Winding`'s), which fills the core for every band and
    /// is not otherwise heard. It is on the core itself, so it
    /// reaches every band whole, whatever they share with each other.
    #[inline]
    pub fn next_beside(&mut self, x: f32, beside: f32) -> f32 {
        let on = self.on;
        let all: f32 = self
            .bands
            .iter()
            .zip(on)
            .filter(|(_, on)| *on)
            .map(|(band, _)| band.felt())
            .sum();
        let share = self.share;
        self.bands
            .iter_mut()
            .zip(on)
            .filter(|(_, on)| *on)
            .fold(x, |sound, (band, _)| {
                let others = (all - band.felt()) * share;
                band.next_beside(sound, others + beside)
            })
    }

    /// How full band `index`'s core is now, 0 to 1, for a meter. A
    /// band that is off has none.
    pub fn full(&self, index: usize) -> f32 {
        match self.on.get(index) {
            Some(true) => self.bands[index].full(),
            _ => 0.0,
        }
    }

    /// The furthest any band's core stood up its curve at the last
    /// sample, and the corners all of them have lately made, for
    /// `Need`.
    #[inline]
    pub fn reach(&self) -> Reach {
        self.bands
            .iter()
            .zip(self.on)
            .filter(|(_, on)| *on)
            .map(|(band, _)| band.reach())
            .fold(Reach::default(), Reach::with)
    }
}

impl<const N: usize> crate::Bend for Coils<N> {
    fn retune(&mut self, rate: f32) {
        self.bands.iter_mut().for_each(|band| band.retune(rate));
    }
}

/// A winding on a core that is not a band: a sound sent through it
/// fills the core and is never heard. A coil's flux is its voltage
/// summed over time, so a low sound fills a core far sooner than a
/// high one at the same level; and as with a band, `size` is the
/// pitch a full level fills the core at, with no more than eight
/// times that under it and no less than an eighth over it. `amount`
/// is how hard it is pushed, as a band's drive is. What comes back
/// is its flux against where the core starts to give way, for
/// `Coils::next_beside` or `Inductor::next_beside`.
#[derive(Debug, Clone, Copy)]
pub struct Winding {
    rate: f64,
    // The sum that runs on, how fast it leaks, and how much of it
    // and of the sound itself is flux.
    sum: f64,
    turn: f64,
    push: f64,
}

impl Winding {
    pub fn new(rate: f32) -> Self {
        let mut made = Self {
            rate: (rate as f64).max(1.0),
            sum: 0.0,
            turn: 0.0,
            push: 0.0,
        };
        made.set(100.0, 0.0);
        made
    }

    pub fn reset(&mut self) {
        self.sum = 0.0;
    }

    /// Sets the core's size, in hertz, and how hard this winding is
    /// pushed, 0 to 1.
    pub fn set(&mut self, size: f32, amount: f32) {
        // A sum that leaks from an eighth of the size down: over
        // that it falls as a coil's flux does, by the pitch.
        let corner = (size.max(1.0) as f64 / MOST_UNDER).min(0.45 * self.rate);
        self.turn = 1.0 - (-2.0 * PI * corner / self.rate).exp();
        let amount = amount.clamp(0.0, 1.0) as f64;
        self.push = MOST_PUSH * amount * amount;
    }

    /// The flux one sample of the sound leaves in the core.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = x as f64;
        self.sum += self.turn * (x - self.sum);
        (self.push * (MOST_UNDER * self.sum + x / MOST_UNDER)) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 96_000.0;

    // How loud a tone at `hz` and `level` comes out at each of the
    // first three multiples of its pitch, against how loud it went
    // in, in dB, once the band has settled.
    fn through(band: CoilBand, coil: CoilShape, hz: f32, level: f32) -> [f64; 3] {
        let mut made = Inductor::new(RATE);
        made.set(&band, &coil);
        let n = RATE as usize;
        let mut sums = [[0.0f64; 2]; 3];
        for i in 0..2 * n {
            let at = 2.0 * PI * hz as f64 * i as f64 / RATE as f64;
            let y = made.next(level * at.sin() as f32) as f64;
            if i >= n {
                for (h, sum) in sums.iter_mut().enumerate() {
                    let turn = at * (h + 1) as f64;
                    sum[0] += y * turn.sin();
                    sum[1] += y * turn.cos();
                }
            }
        }
        sums.map(|[s, c]| {
            let amp = 2.0 * s.hypot(c) / n as f64;
            20.0 * (amp / level as f64).max(1e-12).log10()
        })
    }

    fn bell(hz: f32, gain_db: f32, q: f32) -> CoilBand {
        CoilBand {
            kind: CoilKind::Bell,
            hz,
            gain_db,
            q,
        }
    }

    fn coil(drive: f32, size: f32, iron: f32) -> CoilShape {
        CoilShape { drive, size, iron }
    }

    // A bell's analog gain at a pitch, in dB.
    fn analog(band: CoilBand, hz: f32) -> f64 {
        let x = (hz / band.hz) as f64;
        let root = 10f64.powf(band.gain_db as f64 / 40.0);
        let q = band.q as f64;
        let power = |b: f64| (1.0 - x * x).powi(2) + (b * x).powi(2);
        10.0 * (power(root / q) / power(1.0 / (root * q))).log10()
    }

    #[test]
    fn with_no_drive_it_is_the_plain_bell_at_any_level() {
        for band in [
            bell(200.0, 9.0, 1.0),
            bell(1000.0, -12.0, 3.0),
            bell(60.0, 6.0, 0.7),
        ] {
            for hz in [band.hz * 0.5, band.hz, band.hz * 2.0] {
                for level in [0.001, 1.0] {
                    let [got, second, third] = through(band, coil(0.0, 100.0, 0.5), hz, level);
                    assert!((got - analog(band, hz)).abs() < 0.05, "{band:?} at {hz}");
                    assert!(second < -120.0 && third < -120.0, "{band:?}: it bends");
                }
            }
        }
    }

    #[test]
    fn pushed_quietly_it_is_still_the_plain_bell() {
        let band = bell(200.0, 9.0, 1.5);
        let [got, _, third] = through(band, coil(1.0, 100.0, 0.0), 200.0, 0.001);
        assert!((got - 9.0).abs() < 0.05, "{got}");
        assert!(third < -100.0, "third harmonic at {third}");
    }

    #[test]
    fn pushed_hard_the_band_moves_up_and_widens() {
        let band = bell(200.0, 12.0, 2.0);
        let pushed = coil(0.8, 200.0, 0.0);
        // Quiet, the lift is at its pitch. Loud, less of it is left
        // there, and more of it above: the ring has moved up.
        let at = |hz: f32, level: f32| through(band, pushed, hz, level)[0];
        let (quiet, loud) = (at(200.0, 0.001), at(200.0, 0.7));
        assert!(
            quiet - loud > 2.0,
            "at its pitch: {quiet} quiet, {loud} loud"
        );
        let (quiet_up, loud_up) = (at(300.0, 0.001), at(300.0, 0.7));
        assert!(
            (loud_up - loud) > (quiet_up - quiet) + 1.5,
            "above its pitch it has gained on its pitch: {quiet_up} to {loud_up}"
        );
        // And the lift it still has, somewhere, is less than it was:
        // a filling core widens the ring.
        let most = [200.0f32, 240.0, 280.0, 330.0, 400.0, 500.0]
            .map(|hz| at(hz, 0.7))
            .into_iter()
            .fold(f64::MIN, f64::max);
        assert!(
            most < quiet - 0.5,
            "the most it lifts is {most}, of {quiet}"
        );
    }

    #[test]
    fn what_it_adds_is_odd_harmonics() {
        let band = bell(120.0, 9.0, 1.5);
        let [_, second, third] = through(band, coil(0.8, 120.0, 0.0), 120.0, 0.7);
        assert!(third > -50.0, "the third harmonic is at {third}");
        assert!(second < third - 60.0, "the second is at {second}");
    }

    #[test]
    fn a_band_under_the_coils_size_fills_sooner_than_one_over_it() {
        // The same coil, the same level, each band played at its own
        // pitch: the low one loses more of its lift.
        let lost = |hz: f32| {
            let band = bell(hz, 9.0, 1.5);
            let shape = coil(0.6, 200.0, 0.0);
            through(band, shape, hz, 0.001)[0] - through(band, shape, hz, 0.5)[0]
        };
        let (low, high) = (lost(60.0), lost(2000.0));
        assert!(low > high + 1.0, "{low} dB lost at 60 Hz, {high} at 2 kHz");
        assert!(high < 0.5, "over its size it is hardly pushed: {high}");
    }

    #[test]
    fn steel_bends_sooner_than_nickel_and_gives_up_its_lift_sooner() {
        let band = bell(150.0, 12.0, 3.0);
        // At a level nickel is still straight at, steel has begun.
        const LEVEL: f32 = 0.01;
        let third = |iron: f32| through(band, coil(0.5, 150.0, iron), 150.0, LEVEL)[2];
        assert!(
            third(1.0) > third(0.0) + 6.0,
            "{} and {}",
            third(1.0),
            third(0.0)
        );
        // And at a level between, steel has given up more of its lift:
        // it goes sooner, and its losses damp the ring as it fills.
        let left = |iron: f32| through(band, coil(0.5, 150.0, iron), 150.0, 0.03)[0];
        assert!(
            left(1.0) < left(0.0) - 1.0,
            "{} and {}",
            left(1.0),
            left(0.0)
        );
    }

    #[test]
    fn a_core_is_empty_at_rest_and_full_far_out_whatever_it_is_wound_on() {
        for iron in [0.0, 0.5, 1.0] {
            assert_eq!(coil_fill(0.0, iron), 0.0);
            assert!(coil_fill(20.0, iron) > 0.99);
            assert!(coil_fill(0.5, iron) < coil_fill(1.0, iron));
        }
        assert!(
            coil_fill(0.5, 1.0) > coil_fill(0.5, 0.0),
            "steel goes sooner"
        );
    }

    #[test]
    fn a_shelf_lifts_one_side_of_its_pitch_and_leaves_the_other() {
        let rest = coil(0.0, 100.0, 0.0);
        for (kind, lifted, left) in [
            (CoilKind::LowShelf, 40.0, 4000.0),
            (CoilKind::HighShelf, 12_000.0, 60.0),
        ] {
            let band = CoilBand {
                kind,
                hz: 700.0,
                gain_db: 8.0,
                q: 0.707,
            };
            let at = |hz: f32| through(band, rest, hz, 0.1)[0];
            assert!(
                (at(lifted) - 8.0).abs() < 0.3,
                "{kind:?} lifts {}",
                at(lifted)
            );
            assert!(at(left).abs() < 0.3, "{kind:?} leaves {}", at(left));
            assert!(
                (at(700.0) - 4.0).abs() < 0.3,
                "{kind:?} is half way at its pitch"
            );
        }
    }

    #[test]
    fn a_shelf_pushed_gives_way_round_its_corner_where_the_coil_works() {
        // Far under a low shelf's corner the lift is the capacitor's
        // and far over it there is none; the coil carries the sound
        // round the corner, and that is where a full core shows.
        let band = CoilBand {
            kind: CoilKind::LowShelf,
            hz: 200.0,
            gain_db: 10.0,
            q: 1.0,
        };
        let pushed = coil(0.9, 200.0, 0.0);
        let moved = |hz: f32| {
            (through(band, pushed, hz, 0.001)[0] - through(band, pushed, hz, 0.7)[0]).abs()
        };
        assert!(
            moved(200.0) > 1.0,
            "at its corner it moves {}",
            moved(200.0)
        );
        assert!(moved(20.0) < 0.3, "far under it moves {}", moved(20.0));
        assert!(moved(4000.0) < 0.3, "far over it moves {}", moved(4000.0));
    }

    #[test]
    fn steels_inductance_rises_with_level_before_it_falls() {
        // At a middle level, past the lag's play and short of filling
        // the core, a steel coil is easier to magnetise than at rest:
        // the ring leans down, so under its pitch the band gains on
        // its pitch. Nickel, with no lag, does not.
        let band = bell(300.0, 12.0, 4.0);
        let lean = |iron: f32| {
            let shape = coil(0.5, 300.0, iron);
            let at = |hz: f32, level: f32| through(band, shape, hz, level)[0];
            (at(270.0, 0.02) - at(300.0, 0.02)) - (at(270.0, 0.0005) - at(300.0, 0.0005))
        };
        assert!(lean(1.0) > 0.3, "steel leans down by {}", lean(1.0));
        assert!(lean(0.0).abs() < 0.05, "nickel leans by {}", lean(0.0));
    }

    #[test]
    fn steels_lag_is_a_loss_and_never_a_gain() {
        // A tone that sits inside the play of the lag comes out as it
        // would from the plain bell; one that drags the lag about
        // comes out with less at its pitch, never more.
        let band = bell(300.0, 12.0, 4.0);
        let shape = coil(0.5, 300.0, 1.0);
        let quiet = through(band, shape, 300.0, 0.0002)[0];
        assert!((quiet - 12.0).abs() < 0.1, "inside the play: {quiet}");
        for level in [0.002, 0.01, 0.05, 0.3] {
            let got = through(band, shape, 300.0, level)[0];
            assert!(got < 12.05, "at {level} it lifts {got}");
        }
    }

    // Three bands as a tone stack has them: a low shelf, a bell in
    // the middle and a bell at the top, each lifting.
    fn stack(share: f32, drive: f32) -> Coils<3> {
        let mut made = Coils::<3>::new(RATE);
        let low = CoilBand {
            kind: CoilKind::LowShelf,
            hz: 120.0,
            gain_db: 9.0,
            q: 1.0,
        };
        made.set(0, &low, &coil(drive, 120.0, 0.3));
        made.set(1, &bell(900.0, 6.0, 1.5), &coil(drive, 120.0, 0.3));
        made.set(2, &bell(3000.0, 9.0, 3.0), &coil(drive, 120.0, 0.3));
        made.share(share);
        made
    }

    // How loud a quiet tone at `hz` comes out, in dB against how loud
    // it went in, while a low note at `under` sounds with it; and how
    // loud what the low note has made of it is, either side of it, in
    // dB against the tone as it comes out.
    fn riding(made: &mut Coils<3>, hz: f64, under: f64) -> (f64, f64) {
        let n = RATE as usize;
        let (quiet, low_hz) = (0.001f64, 70.0f64);
        let turn = |f: f64, i: usize| 2.0 * PI * f * i as f64 / RATE as f64;
        let mut sums = [[0.0f64; 2]; 2];
        for i in 0..2 * n {
            let x = quiet * turn(hz, i).sin() + under * turn(low_hz, i).sin();
            let y = made.next(x as f32) as f64;
            if i >= n {
                // The tone itself, and what stands twice the low
                // note's pitch above it: the core fills twice a turn.
                for (sum, f) in sums.iter_mut().zip([hz, hz + 2.0 * low_hz]) {
                    sum[0] += y * turn(f, i).sin();
                    sum[1] += y * turn(f, i).cos();
                }
            }
        }
        let amp = sums.map(|[s, c]| 2.0 * s.hypot(c) / n as f64);
        (
            20.0 * (amp[0] / quiet).log10(),
            20.0 * (amp[1] / amp[0]).max(1e-12).log10(),
        )
    }

    #[test]
    fn with_nothing_shared_bands_on_a_core_are_the_bands_in_a_row() {
        let mut shared = stack(0.0, 0.8);
        let mut row = [Inductor::new(RATE); 3];
        let low = CoilBand {
            kind: CoilKind::LowShelf,
            hz: 120.0,
            gain_db: 9.0,
            q: 1.0,
        };
        row[0].set(&low, &coil(0.8, 120.0, 0.3));
        row[1].set(&bell(900.0, 6.0, 1.5), &coil(0.8, 120.0, 0.3));
        row[2].set(&bell(3000.0, 9.0, 3.0), &coil(0.8, 120.0, 0.3));
        for i in 0..20_000 {
            let x = 0.6 * (i as f32 * 0.011).sin() + 0.2 * (i as f32 * 0.31).sin();
            let want = row.iter_mut().fold(x, |sound, band| band.next(sound));
            assert_eq!(shared.next(x), want, "sample {i}");
        }
    }

    #[test]
    fn on_one_core_a_loud_low_note_moves_a_band_far_above_it() {
        // A quiet tone at the top band's pitch, with a loud low note
        // under it. Each on a core of its own, the top band does not
        // know the low note is there. On one core the low note fills
        // it, and the top band gives up some of its lift.
        let apart = riding(&mut stack(0.0, 0.8), 3000.0, 0.7).0;
        let together = riding(&mut stack(1.0, 0.8), 3000.0, 0.7).0;
        let alone = riding(&mut stack(1.0, 0.8), 3000.0, 0.0).0;
        assert!((apart - alone).abs() < 0.3, "apart {apart}, alone {alone}");
        assert!(apart - together > 1.5, "apart {apart}, together {together}");
    }

    #[test]
    fn on_one_core_the_low_note_is_heard_in_the_band_above_as_it_fills_and_empties() {
        // The core fills twice a turn of the low note, so the tone
        // above is turned up and down at twice its pitch, which puts
        // a tone twice the low note's pitch away either side of it.
        // (The tone is put where no harmonic of the low note lands
        // on what is listened for.)
        let apart = riding(&mut stack(0.0, 0.8), 3035.0, 0.7).1;
        let together = riding(&mut stack(1.0, 0.8), 3035.0, 0.7).1;
        // Apart, what is found there is the low note's own harmonics
        // spilling into the measure, far under the tone; together it
        // is a good deal more.
        assert!(together > -30.0, "together it is at {together}");
        assert!(apart < together - 10.0, "apart it is at {apart}");
    }

    #[test]
    fn played_quietly_a_shared_core_changes_nothing() {
        let apart = riding(&mut stack(0.0, 1.0), 3000.0, 0.0005);
        let together = riding(&mut stack(1.0, 1.0), 3000.0, 0.0005);
        assert!(
            (apart.0 - together.0).abs() < 0.02,
            "{apart:?} {together:?}"
        );
    }

    #[test]
    fn bands_on_one_core_thrown_about_stay_filters() {
        let mut seed = 11u32;
        let mut wild = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1 << 24) as f32
        };
        let mut made = Coils::<3>::new(48_000.0);
        let mut worst = 0.0f32;
        for i in 0..200_000 {
            if i % 131 == 0 {
                made.share(wild());
                for n in 0..3 {
                    made.set(
                        n,
                        &bell(
                            20.0 + wild() * 15_000.0,
                            wild() * 36.0 - 18.0,
                            0.3 + wild() * 8.0,
                        ),
                        &coil(wild(), 20.0 + wild() * 980.0, wild()),
                    );
                }
            }
            worst = worst.max(made.next(wild() * 2.0 - 1.0).abs());
        }
        assert!(worst.is_finite() && worst < 4096.0, "{worst}");
        assert!(made.full(0) >= 0.0 && made.full(7) == 0.0);
    }

    #[test]
    fn told_another_rate_a_band_is_the_same_band_there() {
        use crate::Bend;
        let band = bell(400.0, 9.0, 2.0);
        let mut made = Inductor::new(48_000.0);
        made.set(&band, &coil(0.0, 100.0, 0.0));
        made.retune(RATE);
        let mut sums = [0.0f64; 2];
        let n = RATE as usize;
        for i in 0..2 * n {
            let at = 2.0 * PI * 400.0 * i as f64 / RATE as f64;
            let y = made.next(0.1 * at.sin() as f32) as f64;
            if i >= n {
                sums[0] += y * at.sin();
                sums[1] += y * at.cos();
            }
        }
        let got = 20.0 * (2.0 * sums[0].hypot(sums[1]) / n as f64 / 0.1).log10();
        assert!((got - 9.0).abs() < 0.05, "{got}");
    }

    #[test]
    fn it_says_how_far_up_its_curve_the_core_stands() {
        let mut made = stack(1.0, 0.8);
        assert_eq!(made.reach().up, 0.0);
        let mut most = 0.0f32;
        for i in 0..RATE as usize / 4 {
            made.next(0.7 * (2.0 * PI * 70.0 * i as f64 / RATE as f64).sin() as f32);
            most = most.max(made.reach().up);
        }
        assert!(
            most > 0.5,
            "a loud low note takes it well up its curve: {most}"
        );
    }

    #[test]
    fn at_any_setting_and_any_level_it_stays_a_filter() {
        let mut seed = 7u32;
        let mut wild = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1 << 24) as f32
        };
        for rate in [44_100.0, 192_000.0] {
            let mut made = Inductor::new(rate);
            let mut worst = 0.0f32;
            for i in 0..200_000 {
                if i % 97 == 0 {
                    made.set(
                        &bell(
                            20.0 + wild() * 18_000.0,
                            wild() * 60.0 - 30.0,
                            0.1 + wild() * 39.0,
                        ),
                        &coil(wild(), 20.0 + wild() * 980.0, wild()),
                    );
                }
                worst = worst.max(made.next(wild() * 2.0 - 1.0).abs());
            }
            // A bell of 30 dB lifts a full-scale sound thirty-two
            // times, and one thrown about while it rings can pass
            // that for a moment. It must not run away.
            assert!(worst.is_finite() && worst < 256.0, "at {rate}: {worst}");
        }
    }

    #[test]
    fn its_meter_says_how_full_the_core_is() {
        let mut made = Inductor::new(RATE);
        made.set(&bell(100.0, 9.0, 1.5), &coil(0.9, 100.0, 0.0));
        assert_eq!(made.full(), 0.0);
        let mut most = 0.0f32;
        for i in 0..RATE as usize {
            made.next(0.7 * (2.0 * PI * 100.0 * i as f64 / RATE as f64).sin() as f32);
            most = most.max(made.full());
        }
        assert!(most > 0.5, "{most}");
        made.reset();
        assert_eq!(made.full(), 0.0);
    }
    #[test]
    fn a_band_that_is_off_has_no_part_in_the_sound_or_the_core() {
        // Three bands with the middle one off, against the other two
        // wound as a pair.
        let mut three = stack(1.0, 0.8);
        three.on(1, false);
        let mut pair = Coils::<2>::new(RATE);
        let low = CoilBand {
            kind: CoilKind::LowShelf,
            hz: 120.0,
            gain_db: 9.0,
            q: 1.0,
        };
        pair.set(0, &low, &coil(0.8, 120.0, 0.3));
        pair.set(1, &bell(3000.0, 9.0, 3.0), &coil(0.8, 120.0, 0.3));
        pair.share(1.0);
        for i in 0..20_000 {
            let x = 0.6 * (i as f32 * 0.011).sin() + 0.2 * (i as f32 * 0.31).sin();
            assert_eq!(three.next(x), pair.next(x), "sample {i}");
        }
        assert_eq!(three.full(1), 0.0);
    }

    #[test]
    fn with_every_band_off_the_sound_passes_as_it_came() {
        let mut made = stack(1.0, 0.8);
        (0..3).for_each(|n| made.on(n, false));
        for i in 0..2_000 {
            let x = 0.7 * (i as f32 * 0.05).sin();
            assert_eq!(made.next(x), x);
        }
        assert_eq!(made.reach().up, 0.0);
    }

    #[test]
    fn a_band_turned_back_on_comes_back_empty() {
        let mut made = stack(1.0, 0.8);
        for i in 0..5_000 {
            made.next(0.8 * (i as f32 * 0.011).sin());
        }
        made.on(0, false);
        made.on(0, true);
        assert_eq!(made.full(0), 0.0);
        let mut fresh = Inductor::new(RATE);
        fresh.set(&bell(1000.0, 6.0, 1.0), &coil(0.0, 100.0, 0.0));
        let mut alone = Coils::<1>::new(RATE);
        alone.set(0, &bell(1000.0, 6.0, 1.0), &coil(0.0, 100.0, 0.0));
        alone.next(0.5);
        alone.on(0, false);
        alone.on(0, true);
        assert_eq!(alone.next(0.25), fresh.next(0.25));
    }

    // How far a quiet tone at 3 kHz is lifted by the stack, in dB,
    // with a key at `hz` and `level` sent through a winding pushed
    // by `amount` on a core of size 120.
    fn keyed(hz: f64, level: f64, amount: f32) -> f64 {
        let mut made = stack(1.0, 0.0);
        let mut winding = Winding::new(RATE);
        winding.set(120.0, amount);
        let n = RATE as usize;
        let turn = |f: f64, i: usize| 2.0 * PI * f * i as f64 / RATE as f64;
        let quiet = 0.001;
        let (mut s, mut c) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let key = winding.next((level * turn(hz, i).sin()) as f32);
            let y = made.next_beside((quiet * turn(3000.0, i).sin()) as f32, key) as f64;
            if i >= n {
                s += y * turn(3000.0, i).sin();
                c += y * turn(3000.0, i).cos();
            }
        }
        20.0 * (2.0 * s.hypot(c) / n as f64 / quiet).log10()
    }

    #[test]
    fn with_nothing_beside_it_a_keyed_core_is_the_core() {
        let (mut plain, mut beside) = (stack(1.0, 0.8), stack(1.0, 0.8));
        for i in 0..20_000 {
            let x = 0.6 * (i as f32 * 0.011).sin();
            assert_eq!(plain.next(x), beside.next_beside(x, 0.0), "sample {i}");
        }
    }

    #[test]
    fn a_key_through_a_winding_takes_lift_off_a_band_and_is_never_heard() {
        // The bands have no drive of their own here: only the key
        // can move them.
        let (alone, with) = (keyed(70.0, 0.0, 0.8), keyed(70.0, 0.7, 0.8));
        assert!(alone - with > 1.5, "alone {alone}, keyed {with}");
        // With no push on the winding the key is not there.
        let unpushed = keyed(70.0, 0.7, 0.0);
        assert!((alone - unpushed).abs() < 1e-6, "{alone} and {unpushed}");
        // Silence in is silence out, whatever the key is doing.
        let mut made = stack(1.0, 0.8);
        let mut winding = Winding::new(RATE);
        winding.set(120.0, 1.0);
        for i in 0..20_000 {
            let key = winding.next(0.9 * (i as f32 * 0.005).sin());
            assert_eq!(made.next_beside(0.0, key), 0.0, "sample {i}");
        }
    }

    #[test]
    fn a_low_key_fills_the_core_sooner_than_a_high_one_at_the_same_level() {
        let (low, high) = (keyed(60.0, 0.3, 0.8), keyed(2000.0, 0.3, 0.8));
        assert!(
            high - low > 1.0,
            "a low key leaves {low}, a high one {high}"
        );
    }

    #[test]
    fn a_full_level_at_the_cores_size_is_a_full_push_and_no_pitch_more_than_eight() {
        // What a winding makes of a full-scale tone, at its most.
        let most = |hz: f64| {
            let mut winding = Winding::new(RATE);
            winding.set(120.0, 1.0);
            (0..RATE as usize)
                .map(|i| winding.next((2.0 * PI * hz * i as f64 / RATE as f64).sin() as f32))
                .skip(RATE as usize / 2)
                .fold(0.0f32, |m, f| m.max(f.abs()))
        };
        let at_size = most(120.0) as f64 / MOST_PUSH;
        assert!((at_size - 1.0).abs() < 0.1, "at its size: {at_size}");
        assert!(most(5.0) as f64 / MOST_PUSH < MOST_UNDER + 0.2);
        assert!(most(15_000.0) as f64 / MOST_PUSH > 1.0 / MOST_UNDER - 0.02);
    }
    // How far a quiet tone at `hz` is lifted, in dB, by two shelves on
    // one core (8 dB under 100 Hz, 5 dB over 8 kHz), tapped or plain,
    // with a note at 230 Hz as loud as `under` beneath it.
    fn contour(tapped: bool, hz: f64, under: f64) -> f64 {
        let mut made = Coils::<2>::new(RATE);
        let core = coil(0.8, 500.0, 0.3);
        let shelf = |kind, hz, gain_db| CoilBand {
            kind,
            hz,
            gain_db,
            q: 0.7,
        };
        made.set(0, &shelf(CoilKind::LowShelf, 100.0, 8.0), &core);
        made.set(1, &shelf(CoilKind::HighShelf, 8000.0, 5.0), &core);
        made.share(1.0);
        (0..2).for_each(|n| made.tapped(n, tapped));
        let n = RATE as usize;
        let turn = |f: f64, i: usize| 2.0 * PI * f * i as f64 / RATE as f64;
        let quiet = 0.001;
        let (mut s, mut c) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let x = quiet * turn(hz, i).sin() + under * turn(230.0, i).sin();
            let y = made.next(x as f32) as f64;
            if i >= n {
                s += y * turn(hz, i).sin();
                c += y * turn(hz, i).cos();
            }
        }
        20.0 * (2.0 * s.hypot(c) / n as f64 / quiet).log10()
    }

    #[test]
    fn played_quietly_a_tapped_band_is_the_plain_band() {
        // With no drive the core never fills, and the two are the
        // same to the sample.
        let band = CoilBand {
            kind: CoilKind::LowShelf,
            hz: 100.0,
            gain_db: 8.0,
            q: 0.7,
        };
        let (mut plain, mut tapped) = (Inductor::new(RATE), Inductor::new(RATE));
        plain.set(&band, &coil(0.0, 500.0, 0.3));
        tapped.set(&band, &coil(0.0, 500.0, 0.3));
        tapped.tapped(true);
        for i in 0..20_000 {
            let x = 0.9 * (i as f32 * 0.011).sin() + 0.3 * (i as f32 * 0.4).sin();
            assert_eq!(plain.next(x), tapped.next(x), "sample {i}");
        }
        // And with drive, quiet enough, they agree to a hundredth of
        // a dB.
        for hz in [40.0, 12_000.0] {
            let (a, b) = (contour(false, hz, 0.0), contour(true, hz, 0.0));
            assert!((a - b).abs() < 0.01, "{hz}: {a} and {b}");
        }
    }

    #[test]
    fn a_tapped_lift_gives_way_as_the_core_fills_where_a_plain_one_stays() {
        let low = |tapped, under| contour(tapped, 40.0, under);
        let at_rest = low(true, 0.0);
        assert!((at_rest - 7.7).abs() < 0.3, "at rest it lifts {at_rest}");
        // Louder, less: and less again louder still.
        let (some, more) = (low(true, 0.3), low(true, 0.7));
        assert!(at_rest - some > 2.0, "{at_rest} then {some}");
        assert!(some - more > 0.7, "{some} then {more}");
        // The plain band is as tall as it was, within a dB.
        let plain = low(false, 0.7);
        assert!(
            (low(false, 0.0) - plain).abs() < 1.0,
            "the plain one: {plain}"
        );
    }

    #[test]
    fn a_second_winding_leaves_nothing_standing_however_full_the_core() {
        // A lopsided note fills the core further one way than the
        // other, and a winding on a core passes no steady level.
        for (level, iron) in [(0.1, 0.3), (0.5, 0.3), (0.5, 1.0), (2.0, 1.0)] {
            let mut made = Inductor::new(RATE);
            let band = CoilBand {
                kind: CoilKind::LowShelf,
                hz: 100.0,
                gain_db: 12.0,
                q: 0.7,
            };
            made.set(&band, &coil(1.0, 500.0, iron));
            made.tapped(true);
            let n = RATE as usize;
            let (mut sum, mut power) = (0.0f64, 0.0f64);
            for i in 0..3 * n {
                let w = 2.0 * PI * 55.0 * i as f64 / RATE as f64;
                let x = level * (w.sin() + 0.5 * (2.0 * w + 0.9).sin());
                let y = made.next(x as f32) as f64;
                if i >= 2 * n {
                    sum += y;
                    power += y * y;
                }
            }
            let under = 20.0 * (sum.abs() / n as f64 / (power / n as f64).sqrt()).log10();
            assert!(under < -60.0, "{level} on {iron}: {under:.0} dB");
        }
    }

    #[test]
    fn a_steel_shelf_leaves_nothing_standing_and_nor_does_any_other_band() {
        // Steel's losses move with the swing, and on a lopsided note
        // that leaves the capacitor standing off nought. A shelf is
        // taken off the capacitor; a bell never is.
        for kind in [CoilKind::LowShelf, CoilKind::HighShelf, CoilKind::Bell] {
            for (gain_db, iron) in [(12.0, 1.0), (-12.0, 1.0), (12.0, 0.3), (12.0, 0.0)] {
                for hz in [100.0, 1000.0] {
                    let mut made = Inductor::new(RATE);
                    let band = CoilBand {
                        kind,
                        hz,
                        gain_db,
                        q: 0.7,
                    };
                    made.set(&band, &coil(1.0, 500.0, iron));
                    let n = RATE as usize;
                    let (mut sum, mut power) = (0.0f64, 0.0f64);
                    for i in 0..3 * n {
                        let w = 2.0 * PI * 110.0 * i as f64 / RATE as f64;
                        let x = 0.5 * (w.sin() + 0.5 * (2.0 * w + 0.9).sin());
                        let y = made.next(x as f32) as f64;
                        if i >= 2 * n {
                            sum += y;
                            power += y * y;
                        }
                    }
                    let loud = (power / n as f64).sqrt();
                    let under = 20.0 * (sum.abs() / n as f64 / loud).max(1e-12).log10();
                    assert!(under < -60.0, "{band:?} on {iron}: {under:.0} dB");
                }
            }
        }
    }

    #[test]
    fn a_second_winding_leaves_the_low_notes_where_they_were() {
        // Quiet, a tapped band is the plain one in time as well as in
        // level: a plain filter against the offset would turn 20 Hz by
        // six degrees, a tenth of the lift.
        let band = CoilBand {
            kind: CoilKind::LowShelf,
            hz: 100.0,
            gain_db: 12.0,
            q: 0.7,
        };
        let (mut plain, mut tapped) = (Inductor::new(RATE), Inductor::new(RATE));
        plain.set(&band, &coil(0.7, 500.0, 0.0));
        tapped.set(&band, &coil(0.7, 500.0, 0.0));
        tapped.tapped(true);
        let mut off = 0.0f32;
        for i in 0..2 * RATE as usize {
            let x = 0.001 * (2.0 * PI * 20.0 * i as f64 / RATE as f64).sin() as f32;
            off = off.max((plain.next(x) - tapped.next(x)).abs());
        }
        assert!(off < 4e-6, "off by {off}");
    }

    #[test]
    fn on_one_core_a_loud_low_note_takes_the_lift_off_the_top_as_well() {
        let (was, is) = (contour(true, 12_000.0, 0.0), contour(true, 12_000.0, 0.7));
        assert!(was - is > 2.0, "the top: {was} then {is}");
        let plain = contour(false, 12_000.0, 0.7);
        assert!(plain - is > 1.0, "plain {plain}, tapped {is}");
    }

    #[test]
    fn a_full_core_still_passes_what_a_winding_in_air_would() {
        // However loud, a tapped lift never falls under its floor:
        // 8 dB is 1.51 added, and 0.15 of that is 1.8 dB.
        let least = contour(true, 40.0, 4.0);
        assert!(least > 1.5, "it lifts {least}");
        assert!(least < 4.0, "it lifts {least}");
    }

    #[test]
    fn a_tapped_cut_gives_way_too() {
        let cut = |under: f64| {
            let mut made = Inductor::new(RATE);
            let band = CoilBand {
                kind: CoilKind::LowShelf,
                hz: 100.0,
                gain_db: -8.0,
                q: 0.7,
            };
            made.set(&band, &coil(0.8, 500.0, 0.3));
            made.tapped(true);
            let n = RATE as usize;
            let turn = |f: f64, i: usize| 2.0 * PI * f * i as f64 / RATE as f64;
            let (mut s, mut c) = (0.0f64, 0.0f64);
            for i in 0..2 * n {
                let x = 0.001 * turn(40.0, i).sin() + under * turn(230.0, i).sin();
                let y = made.next(x as f32) as f64;
                if i >= n {
                    s += y * turn(40.0, i).sin();
                    c += y * turn(40.0, i).cos();
                }
            }
            20.0 * (2.0 * s.hypot(c) / n as f64 / 0.001).log10()
        };
        let (was, is) = (cut(0.0), cut(0.7));
        assert!(was < -7.0, "at rest it cuts {was}");
        assert!(is - was > 1.5, "{was} then {is}");
    }

    #[test]
    fn a_narrow_coil_struck_rings_for_seconds_as_a_bar_does() {
        // A bell at 2 kHz as narrow as a struck bar, damped to fall
        // 60 dB in two seconds, set by its Q alone and not stopped
        // short at an equaliser's narrowest.
        let (hz, seconds) = (2000.0f32, 2.0f64);
        let amp = 10f64.powf(12.0 / 40.0);
        let k = 13.8 / (2.0 * PI * hz as f64 * seconds);
        let mut made = Inductor::new(RATE);
        made.set(
            &bell(hz, 12.0, (1.0 / (k * amp)) as f32),
            &CoilShape::default(),
        );
        let n = RATE as usize;
        let ring: Vec<f64> = (0..3 * n)
            .map(|i| {
                let x = if i == 0 { 1.0 } else { 0.0 };
                (made.next(x) - x) as f64
            })
            .collect();
        let peak = |from: usize| {
            ring[from..from + n / 10]
                .iter()
                .fold(0.0f64, |m, s| m.max(s.abs()))
        };
        let fall = 20.0 * (peak(2 * n) / peak(0)).log10();

        assert!((fall + 60.0).abs() < 1.0, "fell {fall} dB in two seconds");
    }

    // How hard the pair below is struck and pushed.
    const STRUCK: f32 = 0.5;
    const DRIVEN: f32 = 0.8;
    // Two coils struck on one core, each filled by the other: by its
    // flux as it swings (`beside`) or by how much of it there lately
    // is (`around`). How loud both ring over their last tenth of a
    // second against their first.
    fn struck_pair(among: bool) -> f64 {
        let amp = 10f64.powf(12.0 / 40.0);
        let coil = CoilShape {
            drive: DRIVEN,
            size: 1000.0,
            iron: 0.0,
        };
        let mut pair = [220.0f32, 330.0].map(|hz| {
            let k = 13.8 / (2.0 * PI * hz as f64 * 3.0);
            let mut made = Inductor::new(RATE);
            made.set(&bell(hz, 12.0, (1.0 / (k * amp)) as f32), &coil);
            made
        });
        let mut eased = [0.0f64; 2];
        let ease = 1.0 - (-1.0 / (0.02 * RATE as f64)).exp();
        let n = RATE as usize;
        let rung: Vec<f64> = (0..n)
            .map(|i| {
                let x = if i < 40 { STRUCK } else { 0.0 };
                let felt = [pair[0].felt() as f64, pair[1].felt() as f64];
                for (e, f) in eased.iter_mut().zip(felt) {
                    *e += ease * (f * f - *e);
                }
                (0..2)
                    .map(|c| {
                        let other = 1 - c;
                        let y = match among {
                            true => pair[c].next_among(x, (2.0 * eased[other]).sqrt() as f32),
                            false => pair[c].next_beside(x, felt[other] as f32),
                        };
                        (y - x) as f64
                    })
                    .sum::<f64>()
            })
            .collect();
        let loud = |from: usize| {
            rung[from..from + n / 10]
                .iter()
                .fold(0.0f64, |m, s| m.max(s.abs()))
        };
        loud(n - n / 10) / loud(0)
    }

    #[test]
    fn struck_coils_filling_one_another_around_ring_down_and_never_grow() {
        let around = struck_pair(true);

        assert!(around < 0.5, "around, the pair is at {around} of its start");
        // What this is for: filled by each other's swing the same pair
        // pumps itself up past where it was struck.
        assert!(struck_pair(false) > 1.0, "beside, the pair grows");
    }

    #[test]
    fn with_nothing_around_it_a_coil_is_the_plain_coil() {
        let band = bell(300.0, 9.0, 2.0);
        let coil = CoilShape {
            drive: 0.8,
            size: 200.0,
            iron: 0.6,
        };
        let (mut plain, mut among) = (Inductor::new(RATE), Inductor::new(RATE));
        plain.set(&band, &coil);
        among.set(&band, &coil);
        for i in 0..4800 {
            let x = 0.7 * (2.0 * PI * 90.0 * i as f64 / RATE as f64).sin() as f32;
            assert_eq!(plain.next(x), among.next_among(x, 0.0), "at {i}");
        }
    }

    #[test]
    fn a_core_filled_around_a_coil_moves_its_band_up_and_leans_it_neither_way() {
        let band = bell(1000.0, 12.0, 4.0);
        let coil = CoilShape {
            drive: 0.6,
            size: 1000.0,
            iron: 0.0,
        };
        // A quiet tone a little over the band, through a coil with the
        // core filled around it and one with it filled beside it.
        let run = |around: f32, beside: f32| {
            let mut made = Inductor::new(RATE);
            made.set(&band, &coil);
            let n = RATE as usize;
            let mut sums = [[0.0f64; 2]; 3];
            for i in 0..2 * n {
                let at = 2.0 * PI * 1200.0 * i as f64 / RATE as f64;
                let x = 0.01 * at.sin() as f32;
                let y = match around > 0.0 {
                    true => made.next_among(x, around),
                    false => made.next_beside(x, beside),
                } as f64;
                if i >= n {
                    for (h, sum) in sums.iter_mut().enumerate() {
                        let a = at * (h + 1) as f64;
                        sum[0] += y * a.sin();
                        sum[1] += y * a.cos();
                    }
                }
            }
            sums.map(|[s, c]| 2.0 * s.hypot(c) / n as f64)
        };
        let alone = run(0.0, 0.0);
        let around = run(0.5, 0.0);
        let beside = run(0.0, 0.5);

        assert!(around[0] > alone[0] * 1.2, "the band moves up to the tone");
        assert!(around[1] < around[0] * 1e-4, "no second harmonic around");
        assert!(beside[1] > around[0] * 1e-3, "beside, the core leans");
    }

    // What a note is lifted by at each level, half a dB at a time from
    // 45 dB down: on its way up from nothing and on its way back.
    fn both_ways(band: CoilBand, coil: CoilShape, note: f64) -> Vec<(f64, f64, f64)> {
        let mut made = Inductor::new(RATE);
        made.set(&band, &coil);
        let turn = (RATE as f64 / note).round() as usize;
        let settles = (0.12 * note).ceil() as usize;
        let mut at = |level: f64| {
            let amp = 10f64.powf(level / 20.0);
            let mut sum = [0.0f64; 2];
            for cycle in 0..settles + 4 {
                for i in 0..turn {
                    let (sin, cos) = (2.0 * PI * i as f64 / turn as f64).sin_cos();
                    let y = made.next((amp * sin) as f32) as f64;
                    if cycle >= settles {
                        sum[0] += y * sin;
                        sum[1] += y * cos;
                    }
                }
            }
            20.0 * (sum[0].hypot(sum[1]) / (2 * turn) as f64 / amp).log10()
        };
        let levels: Vec<f64> = (-90..=0).map(|half| half as f64 / 2.0).collect();
        let up: Vec<f64> = levels.iter().map(|l| at(*l)).collect();
        let down: Vec<f64> = levels.iter().rev().map(|l| at(*l)).collect();
        levels
            .iter()
            .zip(up)
            .zip(down.into_iter().rev())
            .map(|((level, up), down)| (*level, up, down))
            .collect()
    }

    // The page draws where a band catches a note and where it lets go
    // (`coilHold` in kit/ui/kit.js) from sums of its own: these are the
    // same cases as its test's, with what the sums say. Change one and
    // change the other.
    #[test]
    fn a_narrow_lift_catches_a_note_and_keeps_it_as_it_dies() {
        for (hz, gain, q, size, iron, note, catches, lets_go) in [
            (73.4, 12.0, 4.0, 100.0, 0.0, 98.0, -21.4, -24.7),
            (73.4, 12.0, 4.0, 100.0, 0.0, 110.0, -17.5, -21.5),
            (73.4, 18.0, 2.5, 100.0, 0.0, 110.0, -17.4, -20.6),
            (200.0, 9.0, 6.0, 100.0, 0.0, 266.0, -13.0, -18.0),
            (1000.0, 12.0, 4.0, 300.0, 0.0, 1330.0, -8.4, -11.7),
        ] {
            let ways = both_ways(bell(hz, gain, q), coil(0.7, size, iron), note);
            let held: Vec<f64> = ways
                .iter()
                .filter(|(_, up, down)| down - up > 1.0)
                .map(|(level, ..)| *level)
                .collect();
            let (low, high) = (held[0], held[held.len() - 1]);
            assert!(
                (high - catches).abs() < 1.0 && (low - lets_go).abs() < 1.0,
                "{note} Hz in a band at {hz}: caught at {high}, let go at {low}"
            );
            // Just before it lets go it is lifted by nearly all the
            // band has, where on the way up it was lifted by little.
            let (_, up, down) = ways.iter().find(|w| w.0 == low).unwrap();
            assert!(down - up > 0.4 * gain as f64, "{up} up, {down} down");
        }
    }

    #[test]
    fn a_wide_lift_a_cut_a_note_under_it_or_much_steel_holds_nothing() {
        for (gain, q, iron, note) in [
            (12.0, 1.0, 0.0, 98.0),
            (-12.0, 4.0, 0.0, 98.0),
            (12.0, 4.0, 0.0, 65.0),
            (12.0, 4.0, 0.9, 98.0),
        ] {
            let ways = both_ways(bell(73.4, gain, q), coil(0.7, 100.0, iron), note);
            let most = ways
                .iter()
                .map(|(_, up, down)| (down - up).abs())
                .fold(0.0, f64::max);
            assert!(most < 1.0, "{gain} dB at {q}, {note} Hz: {most} dB apart");
        }
    }

    #[test]
    fn a_coils_push_is_the_reach_of_a_flux_of_one() {
        let coil = CoilShape {
            drive: 0.5,
            size: 400.0,
            iron: 0.0,
        };
        let cases = [
            (400.0, 1.0),
            (100.0, 4.0),
            (1600.0, 0.25),
            (10.0, 8.0),
            (20_000.0, 0.125),
        ];
        for (hz, under) in cases {
            let want = 4.0 * 0.25 * under;
            let got = coil_push(&coil, hz);
            assert!((got - want).abs() < 1e-9, "at {hz} Hz: {got}");
        }
        // And it is what the band itself is pushed by: struck and
        // left to ring quietly, its reach is its flux times the push.
        let mut made = Inductor::new(RATE);
        made.set(&bell(400.0, 12.0, 20.0), &coil);
        made.next(0.01);
        let felt = made.felt();
        assert!((made.reach().up - felt.abs()).abs() < 1e-6, "felt {felt}");
    }
}
