//! An equaliser: up to twenty-four bands, each a bell, a shelf, a
//! cut, a notch, a band pass, a tilt or an all pass, on both sides
//! or on the left, the right, the middle or the sides alone.
//!
//! Three things make it more than a row of filters, and
//! `docs/eq.md` has the reasons and the measurements for each.
//!
//! The curves keep their shape to the top of hearing. A filter made
//! the usual way (the bilinear transform) is squeezed toward half
//! the sample rate: a bell at 10 kHz comes out narrower than asked
//! and a high shelf falls short. Here each section is fitted to the
//! curve an analog circuit would give, after Martin Vicanek: the
//! poles where the circuit's ring would put them, and the rest
//! solved so that the curve is right at the points that matter.
//!
//! A band can be moved every sample. The fitted curve is not run as
//! the five numbers it is usually written as, which click and can
//! blow up when they are moved, but turned into the same state
//! variable filter as `Svf`, which stays a filter whatever is done
//! to it; and a move is always eased over a few milliseconds.
//!
//! All of it is in doubles: a 20 Hz bell at 192 kHz is exact.

use std::f64::consts::PI;

/// The most bands an equaliser has.
pub const MOST_EQ_BANDS: usize = 24;
/// The steepest a cut falls, in dB an octave, and the step between
/// one slope and the next.
pub const STEEPEST: u32 = 96;
pub const SLOPE_STEP: u32 = 6;
/// The furthest a band's gain goes either way, in dB.
pub const EQ_GAIN: f32 = 30.0;
/// The narrowest and the widest a band is, as Q.
pub const EQ_Q: (f32, f32) = (0.1, 40.0);
/// The Q at which a cut is flattest (Butterworth) and a bell an
/// octave and a third wide.
pub const EQ_Q_FLAT: f32 = std::f32::consts::FRAC_1_SQRT_2;

// A 96 dB an octave cut is eight sections of 12.
const SECTIONS: usize = (STEEPEST / 12) as usize;
// How fast a move is followed, in ms: each number of each section
// goes through two smoothers of this length, one after the other, so
// a move starts gently and ends gently and is nearly all there in 20
// ms. A straight glide starts and stops with a corner, and a corner
// in a level is a small click; and a glide has to be started again
// each time it is asked for something new, which this does not.
const EASE_MS: f64 = 3.0;
// A move is called done after this many times that, when what is
// left of it is 80 dB under the move itself, and the sections are
// made exactly what was asked.
const EASE_OUT: f64 = 12.0;
// Under this many radians a sample the usual way of making a filter
// is already exact to a thousandth of a dB, and the fitted way is
// working with differences of numbers a million times larger than
// what is left. So low sections are made the usual way.
const LOW: f64 = 0.003;
// Over this many radians a sample (350 Hz at 44.1 kHz) a bell is
// fitted on its lower side; under it, at its peak alone. Both are
// exact there.
const SKIRT: f64 = 0.05;
const TINY: f64 = crate::TINY as f64;

/// What a band does to the pitches round where it is put.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Lifts or cuts round a pitch; `q` is how narrowly.
    Bell,
    /// Lifts or cuts everything under a pitch, 6 or 12 dB an octave.
    LowShelf,
    /// Lifts or cuts everything over a pitch, 6 or 12 dB an octave.
    HighShelf,
    /// Takes away everything under a pitch, 6 to 96 dB an octave.
    LowCut,
    /// Takes away everything over a pitch, 6 to 96 dB an octave.
    HighCut,
    /// Takes away one pitch; `q` is how narrowly.
    Notch,
    /// Keeps what is round a pitch and loses the rest.
    BandPass,
    /// Turns the whole sound about a pitch: `gain_db` up at the top
    /// and as much down at the bottom, 6 or 12 dB an octave.
    Tilt,
    /// Changes no level, only when each pitch arrives.
    AllPass,
}

/// Which part of a stereo sound a band works on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Stereo,
    Left,
    Right,
    Mid,
    Side,
}

/// One band as it is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqBand {
    pub on: bool,
    pub shape: Shape,
    pub hz: f32,
    /// For a bell, a shelf and a tilt. The rest have none.
    pub gain_db: f32,
    /// For a bell, a notch, a band pass and an all pass, how narrow.
    /// For a cut, how much it rings at its corner: `EQ_Q_FLAT` is
    /// flat. A shelf has none.
    pub q: f32,
    /// dB an octave: 6 to 96 in sixes for a cut, 6 or 12 for a shelf
    /// or a tilt. The rest are what they are.
    pub slope: u32,
    pub place: Place,
}

impl Default for EqBand {
    fn default() -> Self {
        Self {
            on: false,
            shape: Shape::Bell,
            hz: 1000.0,
            gain_db: 0.0,
            q: EQ_Q_FLAT,
            slope: 12,
            place: Place::Stereo,
        }
    }
}

impl EqBand {
    /// The band with everything held to what can be: the pitch under
    /// half the rate, the slope one the shape has.
    fn held(mut self, rate: f64) -> Self {
        let top = (0.49 * rate) as f32;
        self.hz = self.hz.clamp(10.0f32.min(top), top);
        self.gain_db = self.gain_db.clamp(-EQ_GAIN, EQ_GAIN);
        self.q = self.q.clamp(EQ_Q.0, EQ_Q.1);
        let sixes = (self.slope / SLOPE_STEP).max(1) * SLOPE_STEP;
        self.slope = match self.shape {
            Shape::LowCut | Shape::HighCut => sixes.min(STEEPEST),
            Shape::LowShelf | Shape::HighShelf | Shape::Tilt => sixes.min(12),
            _ => 12,
        };
        self
    }
}

// One section as the state variable filter runs it: how fast (`g`),
// how damped (`k`), and how much of the sound itself, of its band
// output and of its low output make what comes out.
type Coefs = [f64; 5];
const THROUGH: Coefs = [1.0, 2.0, 1.0, 0.0, 0.0];

// One section as it is usually written: b0 + b1/z + b2/z^2 over
// 1 + a1/z + a2/z^2.
#[derive(Debug, Clone, Copy)]
struct Fitted {
    b: [f64; 3],
    a: [f64; 2],
}

impl Fitted {
    // The same response upside down. What fits a lift, upside down,
    // is the cut that undoes it exactly; every fit here has its
    // zeros inside the circle, so its inverse is a filter.
    fn inverse(self) -> Self {
        let b0 = self.b[0];
        Self {
            b: [1.0 / b0, self.a[0] / b0, self.a[1] / b0],
            a: [self.b[1] / b0, self.b[2] / b0],
        }
    }

    fn scaled(mut self, by: f64) -> Self {
        self.b.iter_mut().for_each(|b| *b *= by);
        self
    }

    // The state variable filter with the same response. Any poles
    // inside the circle are some `g` and `k`, and its three outputs
    // span every numerator there is.
    fn svf(self) -> Coefs {
        let (b, a) = (self.b, self.a);
        let low = (1.0 + a[0] + a[1]).max(1e-300);
        let high = (1.0 - a[0] + a[1]).max(1e-300);
        let g = (low / high).sqrt();
        let d = 4.0 / high;
        let k = 2.0 * (1.0 - a[1]) / (g * high);
        let of_high = d * (b[0] - b[1] + b[2]) / 4.0;
        let of_band = d * (b[0] - b[2]) / (2.0 * g);
        let of_low = d * (b[0] + b[1] + b[2]) / (4.0 * g * g);
        [g, k, of_high, of_band - k * of_high, of_low - of_high]
    }
}

// Where an analog pair of poles at `w` radians a sample, as sharp as
// `q`, rings: the same ring, sampled.
fn poles(w: f64, q: f64) -> [f64; 2] {
    let d = 1.0 / (2.0 * q);
    let r = (-d * w).exp();
    let a1 = match d <= 1.0 {
        true => -2.0 * r * ((1.0 - d * d).sqrt() * w).cos(),
        false => -2.0 * r * ((d * d - 1.0).sqrt() * w).cosh(),
    };
    [a1, r * r]
}

// A response's power at any pitch is three numbers against these
// three, top and bottom (Vicanek's form, which keeps its footing at
// low pitches).
fn phi(w: f64) -> [f64; 3] {
    let p1 = (0.5 * w).sin().powi(2);
    [1.0 - p1, p1, 4.0 * (1.0 - p1) * p1]
}

fn powers(a: [f64; 2]) -> [f64; 3] {
    [
        (1.0 + a[0] + a[1]).powi(2),
        (1.0 - a[0] + a[1]).powi(2),
        -4.0 * a[1],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// The numerator with that power and its zeros inside the circle.
fn numerator(power: [f64; 3]) -> [f64; 3] {
    let (r0, r1) = (power[0].max(0.0).sqrt(), power[1].max(0.0).sqrt());
    let w = 0.5 * (r0 + r1);
    let b0 = 0.5 * (w + (w * w + power[2]).max(0.0).sqrt());
    [b0, 0.5 * (r0 - r1), -power[2] / (4.0 * b0).max(1e-300)]
}

// ---- each shape, fitted

// A bell `lift` times up (1 or more) at `w`, as narrow as `q`. Low
// down it is right at the bottom, right at its peak, and level
// there (Vicanek's). Higher it is right at the bottom, at its peak
// and half way down its lower side instead: that leaves it out only
// toward the very top, in the one smooth way the mending section
// after the bands puts right, where the other leaves a bell near the
// top out on its lower side as well.
fn bell(w: f64, lift: f64, q: f64) -> Fitted {
    let a = poles(w, q * lift.sqrt());
    let (p, pa) = (phi(w), powers(a));
    let up = lift * lift;
    let b0 = pa[0];
    if w > SKIRT {
        let half = phi(0.5 * w);
        // The analog bell's power half an octave... an octave under
        // its peak: (1 - x^2)^2 + (x r / q)^2 over the same with
        // 1 / r for r, at x of a half.
        let (r, x) = (lift.sqrt(), 0.5f64);
        let power = |d: f64| (1.0 - x * x).powi(2) + (x * d / q).powi(2);
        let asked = power(r) / power(1.0 / r);
        let (at_peak, at_half) = (
            dot(pa, p) * up - b0 * p[0],
            dot(pa, half) * asked - b0 * half[0],
        );
        let det = p[1] * half[2] - p[2] * half[1];
        let b1 = (at_peak * half[2] - p[2] * at_half) / det;
        let b2 = (p[1] * at_half - at_peak * half[1]) / det;
        return Fitted {
            b: numerator([b0, b1, b2]),
            a,
        };
    }
    let r1 = dot(pa, p) * up;
    let r2 = (-pa[0] + pa[1] + 4.0 * (p[0] - p[1]) * pa[2]) * up;
    let b2 = (r1 - r2 * p[1] - b0) / (4.0 * p[1] * p[1]);
    let b1 = r2 + b0 + 4.0 * (p[1] - p[0]) * b2;
    Fitted {
        b: numerator([b0, b1, b2]),
        a,
    }
}

// A high cut section: right at the bottom, at its corner and half
// as high again, which is on its slope. Fitting the very top
// instead leaves the slope out, and a steep cut is eight of these.
fn high_cut(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let (p, pa) = (phi(w), powers(a));
    let x = 1.5f64.min(0.95 * PI / w);
    let third = phi(x * w);
    let on_slope = dot(pa, third) / ((1.0 - x * x).powi(2) + (x / q).powi(2)) - pa[0] * third[0];
    let at_corner = dot(pa, p) * q * q - pa[0] * p[0];
    let det = p[1] * third[2] - p[2] * third[1];
    let b1 = (at_corner * third[2] - p[2] * on_slope) / det;
    let b2 = (p[1] * on_slope - at_corner * third[1]) / det;
    Fitted {
        b: numerator([pa[0], b1, b2]),
        a,
    }
}

// A low cut section: nothing at the bottom, right at its corner.
fn low_cut(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let (p, pa) = (phi(w), powers(a));
    let b0 = dot(pa, p).max(0.0).sqrt() * q / (4.0 * p[1]);
    Fitted {
        b: [b0, -2.0 * b0, b0],
        a,
    }
}

// A band pass: nothing at the bottom, all of it at its pitch, and
// level there.
fn band_pass(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let (p, pa) = (phi(w), powers(a));
    let r1 = dot(pa, p);
    let r2 = -pa[0] + pa[1] + 4.0 * (p[0] - p[1]) * pa[2];
    let big2 = (r1 - r2 * p[1]) / (4.0 * p[1] * p[1]);
    let big1 = (r2 + 4.0 * (p[1] - p[0]) * big2).max(0.0);
    let b1 = -0.5 * big1.sqrt();
    let b0 = 0.5 * ((big2 + b1 * b1).max(0.0).sqrt() - b1);
    Fitted {
        b: [b0, b1, -b0 - b1],
        a,
    }
}

// A notch: nothing at its pitch, all of it at the bottom.
fn notch(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let gain = (1.0 + a[0] + a[1]) / (4.0 * (0.5 * w).sin().powi(2));
    Fitted {
        b: [gain, -2.0 * w.cos() * gain, gain],
        a,
    }
}

// A 12 dB an octave high shelf `lift` times up (over 1), its corner
// at `of_top` of half the sample rate: Vicanek's fit, right at the
// bottom, at the top, and at two pitches between that were chosen
// by trying. A corner above the top is still a shelf.
fn high_shelf(of_top: f64, lift: f64) -> Fitted {
    let fc4 = of_top.powi(4);
    let at = |f: f64| {
        let f4 = f.powi(4);
        (
            (fc4 + f4 * lift) / (fc4 + f4 / lift),
            (0.5 * PI * f).sin().powi(2),
        )
    };
    let top = (fc4 + lift) / (fc4 + 1.0 / lift);
    let (h1, p1) = at(of_top / (0.160 + 1.543 * of_top * of_top).sqrt());
    let (h2, p2) = at(of_top / (0.947 + 3.806 * of_top * of_top).sqrt());
    let (d1, d2) = ((h1 - 1.0) * (1.0 - p1), (h2 - 1.0) * (1.0 - p2));
    let (c11, c21) = (-p1 * d1, -p2 * d2);
    let (c12, c22) = (p1 * p1 * (top - h1), p2 * p2 * (top - h2));
    let alpha1 = (c22 * d1 - c12 * d2) / (c11 * c22 - c12 * c21);
    let alpha2 = (d1 - c11 * alpha1) / c12;
    let a = numerator([1.0, alpha2, 0.25 * (alpha1 - alpha2)]);
    let b = numerator([1.0, top * alpha2, 0.25 * (alpha1 - top * alpha2)]);
    Fitted {
        b: [b[0] / a[0], b[1] / a[0], b[2] / a[0]],
        a: [a[1] / a[0], a[2] / a[0]],
    }
}

// A first order section, fitted to the power its analog self has at
// three pitches: the bottom, its corner at `w`, and the top. Pole
// and zero are both found, so it is right at all three.
fn first(w: f64, power_at: impl Fn(f64) -> f64) -> Fitted {
    let p = phi(w);
    let (bottom, corner, top) = (power_at(0.0), power_at(1.0), power_at(PI / w));
    // The bottom's power over the pole's: `a1` is the pole's at the
    // top, with 1 at the bottom.
    let a1 = (p[0] * (corner - bottom) / (p[1] * (top - corner))).max(1e-12);
    let (ra, rb0, rb1) = (a1.sqrt(), bottom.sqrt(), (top * a1).sqrt());
    let a0 = 0.5 * (1.0 + ra);
    Fitted {
        b: [0.5 * (rb0 + rb1) / a0, 0.5 * (rb0 - rb1) / a0, 0.0],
        a: [0.5 * (1.0 - ra) / a0, 0.0],
    }
}

// A 6 dB an octave low cut: nothing at the bottom, rising from it
// as its analog self does, and right at its corner. The top is left
// to the mending section, which a fit at the top instead would leave
// nothing for and be out lower down.
fn low_cut_6(w: f64) -> Fitted {
    let p = phi(w);
    let rise = 4.0 / (w * w);
    let a1 = ((2.0 * rise * p[1] - p[0]) / p[1]).max(1e-12);
    let (ra, rb) = (a1.sqrt(), rise.sqrt());
    let a0 = 0.5 * (1.0 + ra);
    Fitted {
        b: [0.5 * rb / a0, -0.5 * rb / a0, 0.0],
        a: [0.5 * (1.0 - ra) / a0, 0.0],
    }
}

// A 6 dB an octave high shelf `lift` times up (over 1).
fn high_shelf_6(w: f64, lift: f64) -> Fitted {
    let a = lift.sqrt();
    first(w, |x| (1.0 + (a * x).powi(2)) / (1.0 + (x / a).powi(2)))
}

// ---- each shape the usual way, for the lowest pitches

fn plain(w: f64, q: f64, mix: [f64; 3]) -> Coefs {
    [(0.5 * w).tan(), 1.0 / q, mix[0], mix[1], mix[2]]
}

// ---- a band as its sections

// The Q of each pair of poles of a Butterworth cut of `order`, the
// sharpest first.
fn butterworth(order: usize, pair: usize) -> f64 {
    1.0 / (2.0 * ((2 * pair + 1) as f64 * PI / (2 * order) as f64).sin())
}

// The sections a band is, and how many.
fn sections(band: &EqBand, rate: f64) -> ([Coefs; SECTIONS], usize) {
    let mut out = [THROUGH; SECTIONS];
    if !band.on {
        return (out, 0);
    }
    let band = band.held(rate);
    let w = 2.0 * PI * band.hz as f64 / rate;
    let q = band.q as f64;
    let gain = 10f64.powf(band.gain_db as f64 / 20.0);
    let (lift, cut) = (gain.max(1.0 / gain), gain < 1.0);
    let level = (lift - 1.0).abs() < 1e-9;
    // Up or down, a fit is made as a lift and turned over for a cut,
    // so that a cut is exactly what undoes the lift.
    let turned = |fit: Fitted| match cut {
        true => fit.inverse(),
        false => fit,
    };
    let shelf = |slope: u32| match slope {
        6 => turned(high_shelf_6(w, lift)),
        _ => turned(high_shelf(w / PI, lift)),
    };
    let root = 10f64.powf(band.gain_db as f64 / 40.0);
    let count = match band.shape {
        Shape::Bell | Shape::LowShelf | Shape::HighShelf | Shape::Tilt if level => 0,
        Shape::Bell => {
            out[0] = match w < LOW {
                true => plain(w, q * root, [1.0, (root * root - 1.0) / (q * root), 0.0]),
                false => turned(bell(w, lift, q)).svf(),
            };
            1
        }
        Shape::HighShelf => {
            out[0] = match w < LOW && band.slope == 12 {
                true => {
                    let mut c = plain(
                        w,
                        EQ_Q_FLAT as f64,
                        [
                            root * root,
                            (1.0 - root) * root / EQ_Q_FLAT as f64,
                            1.0 - root * root,
                        ],
                    );
                    c[0] *= root.sqrt();
                    c
                }
                false => shelf(band.slope).svf(),
            };
            1
        }
        // A low shelf is a high shelf the other way up, lifted
        // whole by as much.
        Shape::LowShelf => {
            out[0] = match w < LOW && band.slope == 12 {
                true => {
                    let mut c = plain(
                        w,
                        EQ_Q_FLAT as f64,
                        [1.0, (root - 1.0) / EQ_Q_FLAT as f64, root * root - 1.0],
                    );
                    c[0] /= root.sqrt();
                    c
                }
                false => shelf(band.slope).inverse().scaled(gain).svf(),
            };
            1
        }
        // A tilt is a high shelf with the whole brought down by half
        // of what it lifts.
        Shape::Tilt => {
            out[0] = match w < LOW && band.slope == 12 {
                true => {
                    let mut c = plain(
                        w,
                        EQ_Q_FLAT as f64,
                        [
                            root * root,
                            (1.0 - root) * root / EQ_Q_FLAT as f64,
                            1.0 - root * root,
                        ],
                    );
                    c[0] *= root.sqrt();
                    (2..5).for_each(|i| c[i] /= root);
                    c
                }
                false => shelf(band.slope).scaled(1.0 / root).svf(),
            };
            1
        }
        Shape::LowCut | Shape::HighCut => {
            let order = (band.slope / SLOPE_STEP) as usize;
            let low = band.shape == Shape::LowCut;
            let pairs = order / 2;
            for (pair, section) in out.iter_mut().enumerate().take(pairs) {
                // The sharpest pair is the one that rings at the
                // corner, and the one Q is the handle of.
                let q = match pair {
                    0 => butterworth(order, 0) * q / EQ_Q_FLAT as f64,
                    _ => butterworth(order, pair),
                };
                *section = match (w < LOW, low) {
                    (true, true) => plain(w, q, [1.0, -1.0 / q, -1.0]),
                    (true, false) => plain(w, q, [0.0, 0.0, 1.0]),
                    (false, true) => low_cut(w, q).svf(),
                    (false, false) => high_cut(w, q).svf(),
                };
            }
            if order % 2 == 1 {
                out[pairs] = match low {
                    true => low_cut_6(w),
                    false => first(w, |x| 1.0 / (1.0 + x * x)),
                }
                .svf();
            }
            order.div_ceil(2)
        }
        Shape::Notch => {
            out[0] = match w < LOW {
                true => plain(w, q, [1.0, -1.0 / q, 0.0]),
                false => notch(w, q).svf(),
            };
            1
        }
        Shape::BandPass => {
            out[0] = match w < LOW {
                true => plain(w, q, [0.0, 1.0 / q, 0.0]),
                false => band_pass(w, q).svf(),
            };
            1
        }
        // An all pass has no level to fit: it is made the usual way,
        // and what is squeezed toward the top is when, not how much.
        Shape::AllPass => {
            out[0] = plain(w, q, [1.0, -2.0 / q, 0.0]);
            1
        }
    };
    (out, count)
}

// What an analog circuit of the band's kind does at `hz`, in dB:
// what every band is fitted to and held against.
fn analog_db(band: &EqBand, hz: f64) -> f64 {
    let x = hz / band.hz as f64;
    let q = band.q as f64;
    let root = 10f64.powf(band.gain_db as f64 / 40.0);
    // Powers of second order tops and bottoms, as (1, s, s^2).
    let power = |c: [f64; 3]| (c[0] - c[2] * x * x).powi(2) + (c[1] * x).powi(2);
    let flat = EQ_Q_FLAT as f64;
    let ratio = match band.shape {
        Shape::Bell => power([1.0, root / q, 1.0]) / power([1.0, 1.0 / (root * q), 1.0]),
        Shape::HighShelf | Shape::Tilt if band.slope == 12 => {
            root.powi(2) * power([1.0, root.sqrt() / flat, root])
                / power([root, root.sqrt() / flat, 1.0])
                / if band.shape == Shape::Tilt {
                    root * root
                } else {
                    1.0
                }
        }
        Shape::HighShelf | Shape::Tilt => {
            (1.0 + (root * x).powi(2))
                / (1.0 + (x / root).powi(2))
                / if band.shape == Shape::Tilt {
                    root * root
                } else {
                    1.0
                }
        }
        Shape::LowShelf if band.slope == 12 => {
            root.powi(2) * power([root, root.sqrt() / flat, 1.0])
                / power([1.0, root.sqrt() / flat, root])
        }
        Shape::LowShelf => (root.powi(2) + x * x) / (1.0 / root.powi(2) + x * x),
        Shape::LowCut | Shape::HighCut => {
            let order = (band.slope / SLOPE_STEP) as usize;
            let low = band.shape == Shape::LowCut;
            let mut all = 1.0;
            for pair in 0..order / 2 {
                let q = match pair {
                    0 => butterworth(order, 0) * q / flat,
                    _ => butterworth(order, pair),
                };
                let top = if low { x.powi(4) } else { 1.0 };
                all *= top / power([1.0, 1.0 / q, 1.0]);
            }
            if order % 2 == 1 {
                all *= if low { x * x } else { 1.0 } / (1.0 + x * x);
            }
            all
        }
        Shape::Notch => power([1.0, 0.0, 1.0]) / power([1.0, 1.0 / q, 1.0]),
        Shape::BandPass => (x / q).powi(2) / power([1.0, 1.0 / q, 1.0]),
        Shape::AllPass => 1.0,
    };
    10.0 * ratio.max(1e-30).log10()
}

/// What an analog equaliser's band of this kind does at `hz`, in dB:
/// the curve that was asked for.
pub fn eq_analog_db(band: &EqBand, rate: f32, hz: f32) -> f32 {
    match band.on {
        true => analog_db(&band.held(rate as f64), hz as f64) as f32,
        false => 0.0,
    }
}

// How far a band, fitted, still is from its analog self at each of
// the pitches the top is put right at, in dB. Where the analog
// curve is far down (a cut's slope) the difference is not counted:
// nobody hears it, and putting it right would bend what is heard.
fn short(band: &EqBand, rate: f64, at: &[f64; MENDS]) -> [f64; MENDS] {
    if !band.on || band.shape == Shape::AllPass {
        return [0.0; MENDS];
    }
    let band = band.held(rate);
    let (made, count) = sections(&band, rate);
    at.map(|w| {
        let analog = analog_db(&band, w * rate / (2.0 * PI));
        let fitted: f64 = made[..count]
            .iter()
            .map(|c| 20.0 * section_at(c, w).0.max(1e-12).log10())
            .sum();
        ((analog - fitted) * ((analog + 40.0) / 20.0).clamp(0.0, 1.0)).clamp(-6.0, 6.0)
    })
}

// The second order section that is level at the bottom and as near
// as can be to `db` up at each of the pitches the top is put right
// at. Its power is (p0 + b1 p1 + b2 p2) over (p0 + a1 p1 + a2 p2),
// which is a straight sum in the four unknowns once both sides are
// multiplied through, so they are found by least squares; and since
// multiplying through weighs each pitch by what is not yet known,
// it is done a few times, each weighing by the last (Sanathanan and
// Koerner's way). A pitch at half the rate, guessed from the last
// two, keeps the fit from running wild above hearing, and a small
// pull toward doing nothing keeps it tame: the lightest pull that
// gives a section that is one is the one kept.
fn mending(db: [f64; MENDS], at: &[f64; MENDS]) -> Option<Coefs> {
    if db.iter().all(|d| d.abs() < 0.002) {
        return None;
    }
    let mut p = [[0.0, 1.0, 0.0]; MENDS + 1];
    let mut want = [0.0; MENDS + 1];
    for k in 0..MENDS {
        (p[k], want[k]) = (phi(at[k]), 10f64.powf(db[k] / 10.0));
    }
    let beyond = db[MENDS - 1] + 0.5 * (db[MENDS - 1] - db[MENDS - 2]);
    want[MENDS] = 10f64.powf(beyond / 10.0);
    [1e-4, 1e-3, 1e-2]
        .into_iter()
        .find_map(|pull| mended(&p, &want, pull))
}

fn mended(p: &[[f64; 3]; MENDS + 1], want: &[f64; MENDS + 1], pull: f64) -> Option<Coefs> {
    // Both top and bottom have to be the power of something at
    // every pitch, not only where they were fitted.
    let sound = |c: [f64; 3]| {
        c.iter().all(|v| v.is_finite())
            && (0..=32).all(|i| {
                let p1 = i as f64 / 32.0;
                let power = c[0] * (1.0 - p1) + c[1] * p1 + c[2] * 4.0 * p1 * (1.0 - p1);
                (0.01..50.0).contains(&power)
            })
    };
    let mut bottom = [1.0, 1.0, 0.0];
    let mut best = None;
    for _ in 0..5 {
        let mut m = [[0.0; 5]; 4];
        for k in 0..=MENDS {
            let heed = if k == MENDS { 0.5 } else { 1.0 } / (want[k] * dot(bottom, p[k]));
            let row = [p[k][1], p[k][2], -want[k] * p[k][1], -want[k] * p[k][2]].map(|v| v * heed);
            let to = (want[k] - 1.0) * p[k][0] * heed;
            for i in 0..4 {
                (0..4).for_each(|j| m[i][j] += row[i] * row[j]);
                m[i][4] += row[i] * to;
            }
        }
        let tame = pull * (m[0][0] + m[1][1] + m[2][2] + m[3][3]) / 4.0;
        for (i, rest) in [1.0, 0.0, 1.0, 0.0].into_iter().enumerate() {
            m[i][i] += tame;
            m[i][4] += tame * rest;
        }
        let Some(x) = solved(m) else { break };
        let (top, under) = ([1.0, x[0], x[1]], [1.0, x[2], x[3]]);
        if !sound(top) || !sound(under) {
            break;
        }
        (bottom, best) = (under, Some((top, under)));
    }
    best.map(|(top, under)| {
        let (b, a) = (numerator(top), numerator(under));
        Fitted {
            b: b.map(|v| v / a[0]),
            a: [a[1] / a[0], a[2] / a[0]],
        }
        .svf()
    })
}

// Four sums in four unknowns, by elimination.
fn solved(mut m: [[f64; 5]; 4]) -> Option<[f64; 4]> {
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|a, b| m[*a][col].abs().total_cmp(&m[*b][col].abs()))
            .unwrap_or(col);
        m.swap(col, pivot);
        let lead = m[col][col];
        if lead.abs() < 1e-300 {
            return None;
        }
        for row in 0..4 {
            if row != col {
                let by = m[row][col] / lead;
                let from = m[col];
                (col..5).for_each(|k| m[row][k] -= by * from[k]);
            }
        }
    }
    Some(std::array::from_fn(|k| m[k][4] / m[k][k]))
}

// What one section does at `w` radians a sample: how much, as a
// ratio, and how far round, in radians.
fn section_at(c: &Coefs, w: f64) -> (f64, f64) {
    let [g, k, m0, m1, m2] = *c;
    let t = (0.5 * w).tan();
    let (dr, di) = (g * g - t * t, g * k * t);
    let (nr, ni) = (m0 * dr + m2 * g * g, m0 * di + m1 * g * t);
    let size = ((nr * nr + ni * ni) / (dr * dr + di * di)).sqrt();
    (size, ni.atan2(nr) - di.atan2(dr))
}

/// What one band does at `hz`, in dB, once it has been eased to:
/// for drawing a band's own curve.
pub fn eq_band_db(band: &EqBand, rate: f32, hz: f32) -> f32 {
    let (made, count) = sections(band, rate as f64);
    let w = 2.0 * PI * hz as f64 / rate as f64;
    made[..count]
        .iter()
        .map(|c| 20.0 * section_at(c, w).0.max(1e-12).log10())
        .sum::<f64>() as f32
}

// ---- the equaliser

#[derive(Debug, Clone, Copy)]
struct Section {
    now: Coefs,
    // Half way there: the first smoother's, which the second follows.
    mid: Coefs,
    to: Coefs,
    // What `now` comes to in the filter's own sums.
    sums: [f64; 3],
    // What it remembers, for each of two sides.
    held: [[f64; 2]; 2],
    // Whether each side has yet to be given its first sample.
    cold: [bool; 2],
}

impl Section {
    const fn new() -> Self {
        Self {
            now: THROUGH,
            mid: THROUGH,
            to: THROUGH,
            sums: [0.0; 3],
            held: [[0.0; 2]; 2],
            cold: [true; 2],
        }
    }

    fn sum(&mut self) {
        let (g, k) = (self.now[0], self.now[1]);
        let a = 1.0 / (1.0 + g * (g + k));
        self.sums = [a, g * a, g * g * a];
    }

    #[inline(always)]
    fn next(&mut self, side: usize, x: f64) -> f64 {
        // A section that comes in while a sound is going starts as
        // if that sound had always been at the level it is at now.
        // Started empty, it would take the sound as a sudden step
        // and ring at its own pitch, and that ring would be heard
        // as it is eased in.
        if self.cold[side] {
            (self.cold[side], self.held[side]) = (false, [0.0, x]);
        }
        let [s1, s2] = self.held[side];
        let v3 = x - s2;
        let v1 = self.sums[0] * s1 + self.sums[1] * v3;
        let v2 = s2 + self.sums[1] * s1 + self.sums[2] * v3;
        self.held[side] = [2.0 * v1 - s1 + TINY, 2.0 * v2 - s2 + TINY];
        self.now[2] * x + self.now[3] * v1 + self.now[4] * v2
    }
}

#[derive(Debug, Clone, Copy)]
struct Lane {
    // The band as it was last asked for; the band its sections are
    // or were last eased to; and one waiting for those to be eased
    // out so that it can come in.
    asked: EqBand,
    running: EqBand,
    waiting: Option<EqBand>,
    place: Place,
    sections: [Section; SECTIONS],
    // How many sections are running, and how many there will be
    // when the move is done.
    live: usize,
    count: usize,
    // Samples of the move still to go.
    left: u32,
    // How far the band as asked is from its analog self at the two
    // pitches near the top, in dB.
    short: [f64; MENDS],
    // Whether that has yet to be worked out for the band as asked.
    stale: bool,
}

impl Lane {
    const fn new() -> Self {
        Self {
            asked: EqBand {
                on: false,
                shape: Shape::Bell,
                hz: 1000.0,
                gain_db: 0.0,
                q: EQ_Q_FLAT,
                slope: 12,
                place: Place::Stereo,
            },
            running: EqBand {
                on: false,
                shape: Shape::Bell,
                hz: 1000.0,
                gain_db: 0.0,
                q: EQ_Q_FLAT,
                slope: 12,
                place: Place::Stereo,
            },
            waiting: None,
            place: Place::Stereo,
            sections: [Section::new(); SECTIONS],
            live: 0,
            count: 0,
            left: 0,
            short: [0.0; MENDS],
            stale: false,
        }
    }

    // Starts easing to `band`. A section that was not there comes
    // in as a wire tuned as it will be and its mix eased in; one
    // that is going is eased to a wire and then dropped. So a band
    // turned on or off, or changed in kind or slope, glides.
    fn aim(&mut self, band: &EqBand, rate: f64, over: u32) {
        let (made, count) = sections(band, rate);
        self.aim_at(&made, count, over);
    }

    fn aim_at(&mut self, made: &[Coefs; SECTIONS], count: usize, over: u32) {
        let over = over.max(1);
        for (i, section) in self.sections.iter_mut().enumerate() {
            let staying = i < count;
            if !staying && i >= self.live {
                continue;
            }
            if i >= self.live {
                *section = Section::new();
                section.now = [made[i][0], made[i][1], 1.0, 0.0, 0.0];
                section.mid = section.now;
            }
            section.to = match staying {
                true => made[i],
                false => [section.now[0], section.now[1], 1.0, 0.0, 0.0],
            };
        }
        self.live = self.live.max(count);
        self.count = count;
        self.left = over;
    }

    // One sample of the move. At its end the sections are exactly
    // what was asked, and a band waiting to change sides does.
    #[inline]
    fn ease(&mut self, rate: f64, by: f64, over: u32) {
        self.left -= 1;
        let done = self.left == 0;
        for section in &mut self.sections[..self.live] {
            for k in 0..5 {
                section.mid[k] += by * (section.to[k] - section.mid[k]);
                section.now[k] += by * (section.mid[k] - section.now[k]);
            }
            if done {
                (section.now, section.mid) = (section.to, section.to);
            }
            section.sum();
        }
        if done {
            self.live = self.count;
            if let Some(band) = self.waiting.take() {
                (self.place, self.running) = (band.place, band);
                self.aim(&band, rate, over);
            }
        }
    }

    #[inline(always)]
    fn through(&mut self, side: usize, x: f64) -> f64 {
        self.sections[..self.live]
            .iter_mut()
            .fold(x, |x, section| section.next(side, x))
    }

    #[inline]
    fn next(&mut self, left: f64, right: f64) -> (f64, f64) {
        match self.place {
            Place::Stereo => (self.through(0, left), self.through(1, right)),
            Place::Left => (self.through(0, left), right),
            Place::Right => (left, self.through(1, right)),
            Place::Mid => {
                let (mid, side) = (0.5 * (left + right), 0.5 * (left - right));
                let mid = self.through(0, mid);
                (mid + side, mid - side)
            }
            Place::Side => {
                let (mid, side) = (0.5 * (left + right), 0.5 * (left - right));
                let side = self.through(1, side);
                (mid + side, mid - side)
            }
        }
    }
}

// Whether one band is too far from another to glide to. A filter
// that rings, swept a long way in a moment, carries its ringing up
// or down with it and is heard as a chirp; and one kind of filter
// has no half way to another. So a band moved over an octave at
// once, or changed in kind, slope or side, is eased out to nothing
// where it stands and eased in where it is going: 20 ms each. A
// band dragged or automated moves a little at a time, and glides.
fn far(from: &EqBand, to: &EqBand) -> bool {
    from.shape != to.shape
        || from.slope != to.slope
        || from.place != to.place
        || (to.hz / from.hz).log2().abs() > 1.0
}

/// The equaliser. Made once; `set` and `next` never allocate.
#[derive(Debug, Clone)]
pub struct Eq {
    rate: f64,
    // How much of the way each smoother goes a sample, and how many
    // samples a move is given.
    by: f64,
    over: u32,
    lanes: [Lane; MOST_EQ_BANDS],
    // One past the last lane that is doing anything.
    top: usize,
    // What puts the top right, one for each part of the sound: a
    // single first order section each, after the bands.
    mends: [Lane; PARTS.len()],
    // The pitches it is put right at, in radians a sample.
    at: [f64; MENDS],
    // Whether a band has been set since the top was last put right,
    // and how many samples ago that was.
    stale: bool,
    since: u32,
}

const PARTS: [Place; 5] = [
    Place::Stereo,
    Place::Left,
    Place::Right,
    Place::Mid,
    Place::Side,
];
// The pitches the top is put right at: the top of hearing, and
// these shares of the way to it.
const TOP_HZ: f64 = 20_000.0;
const MENDS: usize = 12;
const UNDER_TOP: [f64; MENDS] = [
    0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.78, 0.86, 0.93, 1.0,
];
// The top is put right again at most this often, in samples: a band
// set every sample would otherwise have it worked out every sample,
// which costs more than the band, and it is eased to in any case.
const MEND_EVERY: u32 = 64;

impl Eq {
    pub fn new(rate: f32) -> Self {
        let rate = (rate as f64).max(1.0);
        Self {
            rate,
            by: 1.0 - (-1.0 / (EASE_MS * 0.001 * rate)).exp(),
            over: ((EASE_OUT * EASE_MS * 0.001 * rate) as u32).max(1),
            lanes: [Lane::new(); MOST_EQ_BANDS],
            top: 0,
            mends: PARTS.map(|place| Lane {
                place,
                ..Lane::new()
            }),
            stale: false,
            since: MEND_EVERY,
            at: UNDER_TOP.map(|share| 2.0 * PI * share * TOP_HZ.min(0.45 * rate) / rate),
        }
    }

    /// Forgets the sound that was in it. The bands stay as set.
    pub fn reset(&mut self) {
        for lane in self.lanes.iter_mut().chain(&mut self.mends) {
            for section in &mut lane.sections {
                (section.held, section.cold) = ([[0.0; 2]; 2], [true; 2]);
            }
        }
    }

    /// Band `index` as it is to be from here on. It is eased to in
    /// about 20 ms, so this can be called every sample or once a block
    /// alike; asked for what it already is, it does nothing.
    pub fn set(&mut self, index: usize, band: &EqBand) {
        let Some(lane) = self.lanes.get_mut(index) else {
            return;
        };
        if lane.asked == *band {
            return;
        }
        lane.asked = *band;
        lane.stale = true;
        let off = EqBand {
            on: false,
            ..lane.running
        };
        if !band.on {
            // Off is eased out where it stands, whatever was waiting.
            (lane.waiting, lane.running) = (None, off);
            lane.aim(&off, self.rate, self.over);
        } else if lane.waiting.is_some() {
            // Already on its way out for another: this one comes in
            // in that one's place.
            lane.waiting = Some(*band);
        } else if lane.live > 0 && far(&lane.running.held(self.rate), &band.held(self.rate)) {
            (lane.waiting, lane.running) = (Some(*band), off);
            lane.aim(&off, self.rate, self.over);
        } else {
            (lane.place, lane.running) = (band.place, *band);
            lane.aim(band, self.rate, self.over);
        }
        self.top = self.top.max(index + 1);
        self.stale = true;
    }

    // Puts the top right for the bands as they are now asked. A
    // fitted band is right at the bottom, at its own pitch and
    // nearly everywhere, and a little out toward half the rate,
    // where no second order section can follow an analog curve.
    // What it is out by is smooth and much the same shape for every
    // band, so what all the bands on one part of the sound are out
    // by together is put right by one more section after them.
    fn mend(&mut self) {
        (self.stale, self.since) = (false, 0);
        for lane in &mut self.lanes[..self.top] {
            if lane.stale {
                lane.stale = false;
                lane.short = short(&lane.asked, self.rate, &self.at);
            }
        }
        for mend in &mut self.mends {
            let mut all = [0.0; MENDS];
            for lane in &self.lanes[..self.top] {
                if lane.asked.on && lane.asked.place == mend.place {
                    (0..MENDS).for_each(|k| all[k] += lane.short[k]);
                }
            }
            if all == mend.short {
                continue;
            }
            mend.short = all;
            let mut made = [THROUGH; SECTIONS];
            let count = match mending(all, &self.at) {
                Some(section) => {
                    made[0] = section;
                    1
                }
                None => 0,
            };
            mend.aim_at(&made, count, self.over);
        }
    }

    // What puts the top right for one part of the sound with the
    // bands as asked, worked out afresh: for the curve.
    fn mend_of(&self, part: Place) -> Option<Coefs> {
        let mut all = [0.0; MENDS];
        for lane in &self.lanes[..self.top] {
            if lane.asked.on && lane.asked.place == part {
                let short = short(&lane.asked, self.rate, &self.at);
                (0..MENDS).for_each(|k| all[k] += short[k]);
            }
        }
        mending(all, &self.at)
    }

    /// Ends every move now: the bands are exactly as asked. For when
    /// the sound has not started, so a render begins as it goes on.
    pub fn settle(&mut self) {
        self.mend();
        for lane in self.lanes[..self.top].iter_mut().chain(&mut self.mends) {
            while lane.left > 0 {
                lane.left = 1;
                lane.ease(self.rate, 1.0, 1);
            }
        }
    }

    /// One sample in, one out.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (mut l, mut r) = (left as f64, right as f64);
        self.since = self.since.saturating_add(1);
        if self.stale && self.since >= MEND_EVERY {
            self.mend();
        }
        for lane in &mut self.lanes[..self.top] {
            if lane.left > 0 {
                lane.ease(self.rate, self.by, self.over);
            }
            if lane.live > 0 {
                (l, r) = lane.next(l, r);
            }
        }
        for lane in &mut self.mends {
            if lane.left > 0 {
                lane.ease(self.rate, self.by, self.over);
            }
            if lane.live > 0 {
                (l, r) = lane.next(l, r);
            }
        }
        (l as f32, r as f32)
    }

    /// What the whole equaliser does at `hz` to one part of the
    /// sound, in dB and in radians, once every move is done: for
    /// drawing the curve, which is then the sound. A band on both
    /// sides counts for every part; one on a part counts for that
    /// part alone.
    pub fn response(&self, hz: f32, part: Place) -> (f32, f32) {
        let w = 2.0 * PI * hz as f64 / self.rate;
        let (mut db, mut turn) = (0.0, 0.0);
        for lane in &self.lanes[..self.top] {
            let band = lane.asked;
            if band.place != Place::Stereo && band.place != part {
                continue;
            }
            let (made, count) = sections(&band, self.rate);
            for c in &made[..count] {
                let (size, by) = section_at(c, w);
                db += 20.0 * size.max(1e-12).log10();
                turn += by;
            }
        }
        for place in [Place::Stereo, part] {
            if let Some(section) = self.mend_of(place) {
                let (size, by) = section_at(&section, w);
                db += 20.0 * size.max(1e-12).log10();
                turn += by;
            }
            if part == Place::Stereo {
                break;
            }
        }
        (db as f32, turn as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAU: f64 = std::f64::consts::TAU;

    fn band(shape: Shape, hz: f32, gain_db: f32, q: f32, slope: u32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            slope,
            place: Place::Stereo,
        }
    }

    // The furthest a band strays from its analog self, in dB, at any
    // pitch up to 20 kHz where the analog one is above 40 dB down:
    // further down than that the two differ by more and nobody can
    // hear either.
    fn strays(band: &EqBand, rate: f32) -> f64 {
        let mut eq = Eq::new(rate);
        eq.set(0, band);
        (0..600)
            .map(|i| 10.0 * 2000f64.powf(i as f64 / 599.0))
            .filter(|hz| analog_db(band, *hz) > -40.0)
            // A notch is nothing at one pitch: a hair either side of
            // it the two are far apart in dB and alike to the ear.
            .filter(|hz| band.shape != Shape::Notch || (hz / band.hz as f64).log2().abs() > 0.05)
            .map(|hz| (eq.response(hz as f32, Place::Left).0 as f64 - analog_db(band, hz)).abs())
            .fold(0.0, f64::max)
    }

    // The same bell made the usual way, for what the fitting buys.
    fn usual_bell_db(band: &EqBand, rate: f64, hz: f64) -> f64 {
        let root = 10f64.powf(band.gain_db as f64 / 40.0);
        let q = band.q as f64;
        let c = plain(
            TAU * band.hz as f64 / rate,
            q * root,
            [1.0, (root * root - 1.0) / (q * root), 0.0],
        );
        20.0 * section_at(&c, TAU * hz / rate).0.log10()
    }

    // A tone of `hz` as loud as `size`, `n` samples.
    fn tone(rate: f64, hz: f64, size: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (size * (TAU * hz * i as f64 / rate).sin()) as f32)
            .collect()
    }

    // How loud `x` is at `hz`, by a sum against a tone of that pitch.
    fn level_at(x: &[f32], rate: f64, hz: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let turn = TAU * hz * i as f64 / rate;
            re += *v as f64 * turn.cos();
            im += *v as f64 * turn.sin();
        }
        2.0 * (re * re + im * im).sqrt() / x.len() as f64
    }

    struct Dice(u32);
    impl Dice {
        fn next(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 17;
            self.0 ^= self.0 << 5;
            (self.0 >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    #[test]
    fn with_no_band_on_the_sound_is_untouched() {
        let mut eq = Eq::new(48_000.0);
        eq.set(3, &EqBand::default());
        let mut dice = Dice(5);
        for _ in 0..1000 {
            let (l, r) = (dice.next() - 0.5, dice.next() - 0.5);
            assert_eq!(eq.next(l, r), (l, r));
        }
    }

    #[test]
    fn a_bell_keeps_its_shape_to_the_top_of_hearing_where_the_usual_one_is_squeezed() {
        // A bell at 10 kHz, 12 dB up, at 44.1 kHz. The usual one is
        // narrower than asked on its upper side, and by 16 kHz it is
        // dB short. The fitted one, with the top put right, is
        // within a tenth of a dB all the way to 20 kHz.
        let b = band(Shape::Bell, 10_000.0, 12.0, 1.0, 12);
        let rate = 44_100.0;
        let usual = (0..200)
            .map(|i| 1000.0 + 95.0 * i as f64)
            .map(|hz| (usual_bell_db(&b, rate, hz) - analog_db(&b, hz)).abs())
            .fold(0.0, f64::max);
        let fitted = strays(&b, rate as f32);
        println!("EQ bell at 10k: usual {usual:.2} dB, fitted {fitted:.2} dB");
        assert!(usual > 3.5, "the usual bell strays {usual} dB");
        assert!(fitted < 0.1, "the fitted bell strays {fitted} dB");
    }

    #[test]
    fn every_shape_keeps_near_its_analog_self_at_every_pitch() {
        // The furthest any setting strays, in dB, by where the band
        // is put: under 1 kHz, to 5 kHz, to 10 kHz, and to 16 kHz;
        // over 18 dB of gain either way, widths from Q 0.3 to 10 and
        // every slope, with the top put right. These are what was
        // measured, with a little room (`docs/eq.md` has the table
        // and what it means): nobody publishes theirs. What is left
        // over a quarter of a dB is far down the slopes of cuts and
        // band passes, and bands put above 10 kHz.
        let edges = [1000.0f32, 5000.0, 10_000.0, 16_000.0];
        let pitches = [
            20.0f32, 30.0, 100.0, 300.0, 1000.0, 2000.0, 3000.0, 5000.0, 7000.0, 10_000.0,
            13_000.0, 16_000.0,
        ];
        // Each kind, and the most it may stray in each of the four
        // ranges at 44.1 and 48 kHz, then at 96 kHz and over, where
        // half the rate is far above anything heard.
        let kinds: [(&str, Shape, u32, [f64; 4], f64); 9] = [
            ("bell", Shape::Bell, 12, [0.03, 0.08, 0.09, 0.27], 0.02),
            (
                "high shelf 12",
                Shape::HighShelf,
                12,
                [0.01, 0.03, 0.15, 0.27],
                0.06,
            ),
            (
                "low shelf 12",
                Shape::LowShelf,
                12,
                [0.01, 0.03, 0.15, 0.27],
                0.06,
            ),
            (
                "high shelf 6",
                Shape::HighShelf,
                6,
                [0.03, 0.11, 0.3, 0.4],
                0.18,
            ),
            ("tilt 6", Shape::Tilt, 6, [0.03, 0.11, 0.3, 0.4], 0.18),
            ("high cut", Shape::HighCut, 0, [0.8, 1.4, 2.1, 1.5], 0.38),
            ("low cut", Shape::LowCut, 0, [0.01, 0.02, 0.08, 0.33], 0.03),
            (
                "band pass",
                Shape::BandPass,
                12,
                [1.2, 1.5, 0.7, 1.05],
                0.33,
            ),
            ("notch", Shape::Notch, 12, [0.01, 0.05, 0.28, 1.0], 0.06),
        ];
        let mut failed = Vec::new();
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for (name, shape, slope, low_rate, high_rate) in kinds {
                let ceilings = match rate < 90_000.0 {
                    true => low_rate,
                    false => [high_rate; 4],
                };
                let mut worst = [0.0f64; 4];
                for hz in pitches {
                    let at = edges.iter().position(|e| hz <= *e).unwrap_or(3);
                    let gains: &[f32] = match shape {
                        Shape::Bell | Shape::HighShelf | Shape::LowShelf | Shape::Tilt => {
                            &[-18.0, -6.0, 6.0, 18.0]
                        }
                        _ => &[0.0],
                    };
                    let slopes: &[u32] = match slope {
                        0 => &[6, 12, 18, 24, 48, 96],
                        _ => &[slope],
                    };
                    for q in [0.3f32, EQ_Q_FLAT, 2.0, 10.0] {
                        let cut = matches!(shape, Shape::LowCut | Shape::HighCut);
                        if cut && q != EQ_Q_FLAT {
                            continue;
                        }
                        for (gain, slope) in gains
                            .iter()
                            .flat_map(|g| slopes.iter().map(move |s| (*g, *s)))
                        {
                            let off = strays(&band(shape, hz, gain, q, slope), rate);
                            worst[at] = worst[at].max(off);
                        }
                    }
                }
                println!("EQ {rate} {name:14} {worst:.2?}");
                for (at, (off, ceiling)) in worst.iter().zip(ceilings).enumerate() {
                    if *off > ceiling {
                        failed.push(format!("{name} at {rate}: {off:.2} dB to {} Hz", edges[at]));
                    }
                }
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn many_bands_together_are_as_near_as_one() {
        // The top is put right for all the bands on a part at once,
        // by one section. Eight bells, shelves and tilts thrown
        // anywhere at 44.1 kHz, forty times: together they are within
        // 0.15 dB of their analog selves added up at every pitch to
        // 20 kHz, and nine times in ten within a tenth.
        let mut dice = Dice(404);
        let shapes = [
            Shape::Bell,
            Shape::Bell,
            Shape::Bell,
            Shape::HighShelf,
            Shape::LowShelf,
            Shape::Tilt,
        ];
        let mut all = Vec::new();
        for _ in 0..40 {
            let mut eq = Eq::new(44_100.0);
            let bands: Vec<EqBand> = (0..8)
                .map(|_| EqBand {
                    on: true,
                    shape: shapes[(dice.next() * 6.0) as usize % 6],
                    hz: 40.0 * 400f32.powf(dice.next()),
                    gain_db: 24.0 * dice.next() - 12.0,
                    q: 0.4 * 20f32.powf(dice.next()),
                    slope: 12,
                    place: Place::Stereo,
                })
                .collect();
            bands.iter().enumerate().for_each(|(i, b)| eq.set(i, b));
            let off = (0..300)
                .map(|i| 20.0 * 1000f64.powf(i as f64 / 299.0))
                .map(|hz| {
                    let asked: f64 = bands.iter().map(|b| analog_db(b, hz)).sum();
                    (eq.response(hz as f32, Place::Left).0 as f64 - asked).abs()
                })
                .fold(0.0, f64::max);
            all.push(off);
        }
        all.sort_by(f64::total_cmp);
        println!(
            "EQ eight bands: worst {:.2} dB, nine in ten {:.2}",
            all[39], all[35]
        );
        assert!(all[39] < 0.15 && all[35] < 0.1, "{all:.2?}");
    }

    #[test]
    fn a_cut_is_exactly_what_undoes_the_lift() {
        for shape in [Shape::Bell, Shape::HighShelf, Shape::LowShelf] {
            for slope in [6, 12] {
                for hz in [200.0f32, 3000.0, 14_000.0] {
                    let up = band(shape, hz, 9.0, 1.4, slope);
                    let down = EqBand {
                        gain_db: -9.0,
                        ..up
                    };
                    for at in [50.0f32, 500.0, 2000.0, 8000.0, 19_000.0] {
                        let both = eq_band_db(&up, 48_000.0, at) + eq_band_db(&down, 48_000.0, at);
                        assert!(
                            both.abs() < 1e-4,
                            "{shape:?} {slope} {hz}: {both} dB at {at}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_cut_falls_as_steeply_as_it_is_asked() {
        // An octave past its corner a cut of N dB an octave is N dB
        // down, give or take what the corner rounds off, and at its
        // corner it is 3 dB down whatever the slope.
        for slope in (6..=96).step_by(6) {
            for (shape, octave) in [(Shape::LowCut, 250.0), (Shape::HighCut, 4000.0)] {
                let b = band(shape, 1000.0, 0.0, EQ_Q_FLAT, slope);
                let corner = eq_band_db(&b, 48_000.0, 1000.0);
                let past = eq_band_db(&b, 48_000.0, octave) as f64;
                assert!((corner + 3.01).abs() < 0.05, "{shape:?} {slope}: {corner}");
                let want = -2.0 * slope as f64;
                assert!(
                    (past - want).abs() < 1.5,
                    "{shape:?} {slope}: {past} dB two octaves past, for {want}"
                );
            }
        }
    }

    #[test]
    fn the_curve_drawn_is_the_sound() {
        // Tones through a busy equaliser come out as loud as the
        // curve says, to a hundredth of a dB.
        let rate = 48_000.0;
        let mut eq = Eq::new(rate as f32);
        eq.set(0, &band(Shape::LowCut, 60.0, 0.0, 1.0, 24));
        eq.set(1, &band(Shape::Bell, 250.0, -6.0, 2.0, 12));
        eq.set(2, &band(Shape::Bell, 3000.0, 9.0, 0.8, 12));
        eq.set(3, &band(Shape::HighShelf, 9000.0, 5.0, 0.7, 12));
        eq.set(4, &band(Shape::Notch, 6000.0, 0.0, 8.0, 12));
        eq.set(5, &band(Shape::Tilt, 1000.0, 3.0, 0.7, 6));
        eq.set(6, &band(Shape::HighCut, 17_000.0, 0.0, 0.7, 48));
        eq.settle();
        for hz in [
            40.0, 100.0, 250.0, 1000.0, 3000.0, 5500.0, 9000.0, 15_000.0, 18_000.0,
        ] {
            let mut eq = eq.clone();
            let input = tone(rate, hz, 0.25, 96_000);
            let out: Vec<f32> = input.iter().map(|x| eq.next(*x, *x).0).collect();
            let heard = 20.0 * (level_at(&out[48_000..], rate, hz) / 0.25).log10();
            let drawn = eq.response(hz as f32, Place::Left).0 as f64;
            assert!(
                (heard - drawn).abs() < 0.01,
                "{hz} Hz: heard {heard} dB, drawn {drawn}"
            );
        }
    }

    #[test]
    fn a_low_bell_at_a_high_rate_is_exact() {
        // 20 Hz, 12 dB up, Q 4, at 192 kHz: where filters kept in
        // single numbers go wrong. Three tones go through; what
        // comes out, less what the curve says should, is 140 dB
        // under the tones.
        let rate = 192_000.0;
        let mut eq = Eq::new(rate as f32);
        eq.set(0, &band(Shape::Bell, 20.0, 12.0, 4.0, 12));
        eq.settle();
        let n = 6 * 192_000;
        let tones = [20.0, 31.0, 1000.0];
        let mut wrong = 0.0f64;
        let mut out = vec![0.0f64; n];
        // In doubles end to end, as the bands themselves are: a
        // sample going out in singles can hold no more than 150 dB.
        let lane = &mut eq.lanes[0];
        for (i, y) in out.iter_mut().enumerate() {
            let x: f64 = tones
                .iter()
                .map(|hz| 0.1 * (TAU * hz * i as f64 / rate).sin())
                .sum();
            *y = lane.next(x, x).0;
        }
        for (i, y) in out.iter().enumerate().skip(4 * 192_000) {
            let should: f64 = tones
                .iter()
                .map(|hz| {
                    let (size, by) = section_at(&lane.sections[0].to, TAU * hz / rate);
                    0.1 * size * (TAU * hz * i as f64 / rate + by).sin()
                })
                .sum();
            wrong = wrong.max((y - should).abs());
        }
        let under = 20.0 * (wrong / 0.1).log10();
        assert!(under < -140.0, "{under} dB");
    }

    #[test]
    fn a_band_on_one_part_leaves_the_other_alone() {
        let mut dice = Dice(9);
        let input: Vec<(f32, f32)> = (0..4000)
            .map(|_| (dice.next() - 0.5, dice.next() - 0.5))
            .collect();
        let b = band(Shape::Bell, 2000.0, 12.0, 1.0, 12);
        let through = |place: Place| {
            let mut eq = Eq::new(48_000.0);
            eq.set(0, &EqBand { place, ..b });
            eq.settle();
            input
                .iter()
                .map(|(l, r)| eq.next(*l, *r))
                .collect::<Vec<_>>()
        };
        let left = through(Place::Left);
        let right = through(Place::Right);
        let mid = through(Place::Mid);
        let side = through(Place::Side);
        for (i, (l, r)) in input.iter().enumerate() {
            assert_eq!(left[i].1, *r);
            assert_eq!(right[i].0, *l);
            // The sides of a band on the middle are the sides that
            // came in, and the other way about.
            let (m, s) = (0.5 * (l + r), 0.5 * (l - r));
            assert!((0.5 * (mid[i].0 - mid[i].1) - s).abs() < 1e-6);
            assert!((0.5 * (side[i].0 + side[i].1) - m).abs() < 1e-6);
        }
        assert!(
            left.iter()
                .zip(&input)
                .any(|(a, b)| (a.0 - b.0).abs() > 0.01)
        );
        assert!(
            mid.iter()
                .zip(&input)
                .any(|(a, b)| (a.0 - b.0).abs() > 0.01)
        );
        assert!(
            side.iter()
                .zip(&input)
                .any(|(a, b)| (a.0 - b.0).abs() > 0.01)
        );
    }

    // How loud the top of `x` is (over 8 kHz or so), in dB against
    // full scale, at its loudest moment: where a click shows.
    fn click_db(x: &[f32]) -> f64 {
        let (mut a, mut b) = (0.0f64, 0.0f64);
        let mut worst = 0.0f64;
        // Not the first samples, where the note itself starts.
        for pair in x[100..].windows(3) {
            // Twice differenced, twice smoothed.
            let d = pair[2] as f64 - 2.0 * pair[1] as f64 + pair[0] as f64;
            a += 0.5 * (d - a);
            b += 0.5 * (a - b);
            worst = worst.max(b.abs());
        }
        20.0 * worst.max(1e-12).log10()
    }

    #[test]
    fn a_band_thrown_about_while_a_low_note_sounds_never_clicks() {
        // A 60 Hz note has nothing near the top. Every 50 ms every
        // setting of four bands is thrown somewhere else: pitch,
        // gain, width, kind, slope, side, on and off. A click would
        // put a spike at the top. What is there is 58 dB down or
        // more, and it is the note itself changing level by tens of
        // dB in a few ms, which is what was asked for. The same
        // throws with nothing eased put the top at full scale.
        let rate = 48_000.0;
        let input = tone(rate, 60.0, 0.5, 20 * 48_000);
        let shapes = [
            Shape::Bell,
            Shape::LowShelf,
            Shape::HighShelf,
            Shape::LowCut,
            Shape::HighCut,
            Shape::Notch,
            Shape::Tilt,
            Shape::AllPass,
        ];
        let places = [
            Place::Stereo,
            Place::Left,
            Place::Mid,
            Place::Side,
            Place::Right,
        ];
        let run = |eased: bool| {
            let mut eq = Eq::new(rate as f32);
            let mut dice = Dice(77);
            let mut out = Vec::with_capacity(input.len());
            for (i, x) in input.iter().enumerate() {
                if i % 2400 == 0 {
                    for index in 0..4 {
                        let shape = shapes[(dice.next() * 8.0) as usize % 8];
                        eq.set(
                            index,
                            &EqBand {
                                on: dice.next() > 0.15,
                                shape,
                                // Cuts and notches kept off the note
                                // itself, whose own level would
                                // otherwise be the thing thrown.
                                hz: 20.0 * 1000f32.powf(dice.next()),
                                gain_db: 48.0 * dice.next() - 24.0,
                                q: 0.3 * 60f32.powf(dice.next()),
                                slope: 6 * (1 + (dice.next() * 16.0) as u32),
                                place: places[(dice.next() * 5.0) as usize % 5],
                            },
                        );
                    }
                    if !eased {
                        eq.settle();
                    }
                }
                let (l, r) = eq.next(*x, *x);
                assert!(
                    l.is_finite() && r.is_finite() && l.abs() < 100.0,
                    "{i}: {l}"
                );
                out.push(l);
            }
            click_db(&out)
        };
        let (eased, thrown) = (run(true), run(false));
        println!("EQ clicks: eased {eased:.1} dB, thrown {thrown:.1} dB");
        assert!(eased < -58.0, "eased: {eased} dB at the top");
        assert!(thrown > eased + 50.0, "thrown {thrown} dB, eased {eased}");
    }

    #[test]
    fn a_band_swept_every_sample_stays_a_filter() {
        // A sharp, tall bell swept from the bottom to the top and
        // back twenty times a second, set anew every sample, with
        // noise going in. It stays bounded by what a 24 dB bell can
        // give, and at rest again it is the band it was.
        for rate in [44_100.0f32, 96_000.0] {
            let mut eq = Eq::new(rate);
            let mut dice = Dice(3);
            let mut loudest = 0.0f32;
            for i in 0..(2.0 * rate) as usize {
                let turn = (TAU * 20.0 * i as f64 / rate as f64).sin() as f32;
                eq.set(
                    0,
                    &band(
                        Shape::Bell,
                        20.0 * 1000f32.powf(0.5 + 0.5 * turn),
                        24.0 * turn,
                        20.0,
                        12,
                    ),
                );
                let x = dice.next() - 0.5;
                let (l, r) = eq.next(x, -x);
                assert!(l.is_finite() && r.is_finite());
                loudest = loudest.max(l.abs()).max(r.abs());
            }
            assert!(loudest < 16.0, "{rate}: {loudest}");
        }
    }

    #[test]
    fn at_any_rate_and_any_setting_a_band_is_a_filter() {
        // Every corner of every setting, at rates down to ones only
        // a validator asks for: the sections are numbers and what
        // comes out is bounded.
        let shapes = [
            Shape::Bell,
            Shape::LowShelf,
            Shape::HighShelf,
            Shape::LowCut,
            Shape::HighCut,
            Shape::Notch,
            Shape::BandPass,
            Shape::Tilt,
            Shape::AllPass,
        ];
        for rate in [1000.0f32, 8000.0, 44_100.0, 192_000.0, 768_000.0] {
            for shape in shapes {
                for hz in [0.0f32, 10.0, 137.0, 20_000.0, 1e9] {
                    for gain in [-100.0f32, -30.0, 0.0, 30.0, 100.0] {
                        for q in [0.0f32, 0.1, 40.0, 1e6] {
                            for slope in [0u32, 6, 12, 96, 1000] {
                                let b = band(shape, hz, gain, q, slope);
                                let (made, count) = sections(&b, rate as f64);
                                for c in &made[..count] {
                                    assert!(
                                        c.iter().all(|v| v.is_finite()) && c[0] > 0.0 && c[1] > 0.0,
                                        "{rate} {b:?}: {c:?}"
                                    );
                                }
                                let mut eq = Eq::new(rate);
                                eq.set(0, &b);
                                eq.settle();
                                let mut loudest = 0.0f32;
                                for i in 0..400 {
                                    let x = if i == 0 { 1.0 } else { 0.0 };
                                    loudest = loudest.max(eq.next(x, x).0.abs());
                                }
                                assert!(loudest.is_finite() && loudest < 1e4, "{rate} {b:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
