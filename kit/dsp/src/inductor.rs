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
//!
//! It bends the sound, so a plugin runs it through the kit's
//! oversampler (`docs/quality.md`).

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

/// The band the coil makes: a bell at `hz`, lifting or cutting by
/// `gain_db`, as narrow as `q`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoilBand {
    pub hz: f32,
    pub gain_db: f32,
    pub q: f32,
}

impl Default for CoilBand {
    fn default() -> Self {
        Self {
            hz: 1000.0,
            gain_db: 0.0,
            q: std::f32::consts::FRAC_1_SQRT_2,
        }
    }
}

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
const STEEL_LOSS: f64 = 0.6;

/// How full the core is at a flux, 0 to 1: `u` is the flux against
/// where the core starts to give way. Nickel holds and then goes;
/// steel goes early and gently.
pub fn coil_fill(u: f32, iron: f32) -> f32 {
    let u2 = (u * u) as f64;
    let nickel = u2 * u2 / (1.0 + u2 * u2);
    let steel = u2 / (1.0 + u2);
    (nickel + (steel - nickel) * iron.clamp(0.0, 1.0) as f64) as f32
}

#[derive(Debug, Clone, Copy)]
pub struct Inductor {
    rate: f64,
    // The band: how fast, how damped, and how much of the ring is
    // added to the sound.
    g: f64,
    k: f64,
    lift: f64,
    // The coil: how hard it is pushed, what it is wound on.
    push: f64,
    iron: f32,
    // What the circuit remembers: the flux in the coil and the
    // charge on the capacitor, each as the filter's sum.
    flux: f64,
    charge: f64,
    // How full the core was at the last sample.
    full: f64,
}

impl Inductor {
    pub fn new(rate: f32) -> Self {
        let mut made = Self {
            rate: (rate as f64).max(1.0),
            g: 0.0,
            k: 1.0,
            lift: 0.0,
            push: 0.0,
            iron: 0.0,
            flux: 0.0,
            charge: 0.0,
            full: 0.0,
        };
        made.set(&CoilBand::default(), &CoilShape::default());
        made
    }

    pub fn reset(&mut self) {
        self.flux = 0.0;
        self.charge = 0.0;
        self.full = 0.0;
    }

    /// Sets the band and the coil. Cheap enough for every sample.
    pub fn set(&mut self, band: &CoilBand, coil: &CoilShape) {
        let hz = (band.hz as f64).clamp(10.0, 0.45 * self.rate);
        let amp = 10f64.powf(band.gain_db.clamp(-30.0, 30.0) as f64 / 40.0);
        let q = (band.q as f64).clamp(0.1, 40.0);
        self.g = (PI * hz / self.rate).tan();
        self.k = 1.0 / (q * amp);
        self.lift = self.k * (amp * amp - 1.0);
        let drive = coil.drive.clamp(0.0, 1.0) as f64;
        let under = (coil.size.max(1.0) as f64 / hz).clamp(1.0 / MOST_UNDER, MOST_UNDER);
        self.push = MOST_PUSH * drive * drive * under;
        self.iron = coil.iron.clamp(0.0, 1.0);
    }

    // How full the core is at a flux.
    #[inline]
    fn fill(&self, flux: f64) -> f64 {
        coil_fill((flux * self.push) as f32, self.iron) as f64
    }

    /// One sample through the band.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let (g, floor) = (self.g, COIL_FLOOR as f64);
        // Twice round: the core as full as it last was gives a flux,
        // and that flux says how full the core is.
        let mut full = self.full;
        let mut flux = 0.0;
        let mut hard = 1.0;
        for _ in 0..2 {
            // How hard the core is to magnetise: once at rest, and
            // one over the floor when full. The current is the flux
            // times that. Steel's losses damp the ring as it fills.
            hard = 1.0 + (1.0 / floor - 1.0) * full;
            let k = self.k + STEEL_LOSS * self.iron as f64 * full;
            flux = (g * (x - self.charge) + self.flux) / (1.0 + g * hard * (k + g));
            full = self.fill(flux);
        }
        let current = hard * flux;
        let across = g * current + self.charge;
        self.flux = 2.0 * flux - self.flux;
        self.charge = 2.0 * across - self.charge;
        self.full = full;
        let out = x + self.lift * current;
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
        CoilBand { hz, gain_db, q }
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
}
