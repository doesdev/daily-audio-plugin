//! What a setting is measured in. A VST3 is told every setting from 0
//! to 1. Most say what that is in their own units, and a chain shows
//! and keeps those; one that does not is shown as it is told.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unit {
    /// Its own, which it turns to and from 0 to 1 itself.
    Own(f64, f64),
    /// Whole steps from nought, for one that has steps and no units.
    Steps(f64),
    /// As it is told.
    Told,
}

pub type Units = BTreeMap<u32, Unit>;

// How far one may come back from where it was sent, of its whole
// reach.
const NEAR: f64 = 1e-3;

impl Unit {
    /// What one with `steps` whole steps, or none, is measured in, as
    /// it says by the two ways it is turned.
    pub fn of(steps: i32, plain: impl Fn(f64) -> f64, told: impl Fn(f64) -> f64) -> Self {
        let (lo, hi) = (plain(0.0), plain(1.0));
        let sound = lo.is_finite() && hi.is_finite() && hi > lo;
        let count = steps.max(0) as f64;
        let marks = match steps {
            1.. => steps.min(8),
            _ => 8,
        };
        let there = |k: i32| match steps {
            1.. => k as f64 / count,
            _ => k as f64 / 8.0,
        };
        // Its two ways need only agree on where it is in its own units.
        // One that is rounded there comes back from 0 to 1 somewhere
        // else, and further off the more its scale is bent.
        let agrees = (told(lo).abs() < NEAR && (told(hi) - 1.0).abs() < NEAR)
            && (0..=marks).all(|k| {
                let at = plain(there(k));
                (plain(told(at)) - at).abs() < NEAR * (hi - lo)
            });
        // Steps from nought to one that it does not itself keep to are
        // steps nobody has given a unit, and are counted.
        let between = 0.3 / count.max(1.0);
        let bare = steps > 1 && (lo, hi) == (0.0, 1.0) && plain(between) == between;
        match (sound && agrees && !bare, steps) {
            (true, _) => Self::Own(lo, hi),
            (false, 1..) => Self::Steps(count),
            (false, _) => Self::Told,
        }
    }

    /// Whether one with `steps` is every whole number between its ends
    /// and nothing else. One that goes by tenths, or by more at one
    /// end than at the other, goes wherever it is put and rounds that
    /// itself.
    pub fn is_whole(self, steps: i32, plain: impl Fn(f64) -> f64) -> bool {
        let count = steps as f64;
        match self {
            Self::Steps(_) => true,
            Self::Told => false,
            Self::Own(lo, hi) => {
                let marks = 0..=steps.min(8);
                let on = |k: i32| (plain(k as f64 / count) - lo - k as f64).abs() < NEAR;
                steps > 0 && hi - lo == count && lo.fract() == 0.0 && marks.into_iter().all(on)
            }
        }
    }

    pub fn ends(self) -> (f64, f64) {
        match self {
            Self::Own(lo, hi) => (lo, hi),
            Self::Steps(count) => (0.0, count),
            Self::Told => (0.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_is_in_its_own_units_where_it_has_any_that_can_be_trusted() {
        type Turn = fn(f64) -> f64;
        let same: Turn = |x| x;
        let cases: [(&str, i32, Turn, Turn, Unit); 12] = [
            (
                "in dB",
                0,
                |x| x * 48.0 - 24.0,
                |x| (x + 24.0) / 48.0,
                Unit::Own(-24.0, 24.0),
            ),
            (
                "bent",
                0,
                |x| 20.0 * 1000f64.powf(x),
                |x| (x / 20.0).log(1000.0),
                Unit::Own(20.0, 20_000.0),
            ),
            (
                "rounded",
                0,
                |x| (x * 300.0 - 150.0).round() / 10.0,
                |x| (x + 15.0) / 30.0,
                Unit::Own(-15.0, 15.0),
            ),
            (
                "bent and rounded, to nothing at its low end",
                0,
                |x| (x.powi(3) * 100.0).round() / 10.0,
                |x| (x / 10.0).cbrt(),
                Unit::Own(0.0, 10.0),
            ),
            ("no units", 0, same, same, Unit::Own(0.0, 1.0)),
            ("one way only", 0, |x| x * 10.0, same, Unit::Told),
            ("upside down", 0, |x| 1.0 - x, |x| 1.0 - x, Unit::Told),
            (
                "steps",
                4,
                |x| (x * 4.0).round() + 1.0,
                |x| (x - 1.0) / 4.0,
                Unit::Own(1.0, 5.0),
            ),
            (
                "steps of a tenth",
                300,
                |x| (x * 300.0 - 150.0).round() / 10.0,
                |x| (x + 15.0) / 30.0,
                Unit::Own(-15.0, 15.0),
            ),
            (
                "steps of a hundredth",
                100,
                |x| (x * 100.0).round() / 100.0,
                same,
                Unit::Own(0.0, 1.0),
            ),
            ("steps with no units", 4, same, same, Unit::Steps(4.0)),
            ("nothing", 0, |_| f64::NAN, |_| 0.0, Unit::Told),
        ];
        for (what, steps, plain, told, wanted) in cases {
            assert_eq!(Unit::of(steps, plain, told), wanted, "{what}");
        }
    }

    #[test]
    fn only_every_whole_number_between_its_ends_is_whole_numbers() {
        type Turn = fn(f64) -> f64;
        let cases: [(&str, i32, Turn, bool); 5] = [
            ("one to five", 4, |x| (x * 4.0).round() + 1.0, true),
            ("tenths", 40, |x| (x * 40.0).round() / 10.0, false),
            ("bent", 100, |x| (x * x * 100.0).round(), false),
            ("no steps", 0, |x| x * 4.0, false),
            ("steps with no units", 4, |x| x, true),
        ];
        for (what, steps, plain, wanted) in cases {
            let told = |at: f64| {
                let places = (0..=1000).map(|k| k as f64 / 1000.0);
                let nearest = |a: &f64, b: &f64| {
                    let off = |x: f64| (plain(x) - at).abs();
                    off(*a).total_cmp(&off(*b))
                };
                match (at - plain(1.0)).abs() < 1e-9 {
                    true => 1.0,
                    false => places.min_by(nearest).unwrap(),
                }
            };
            let unit = Unit::of(steps, plain, told);
            assert_eq!(unit.is_whole(steps, plain), wanted, "{what}: {unit:?}");
        }
    }
}
