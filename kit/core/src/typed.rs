//! What a person types for a setting that is a number, read. The page
//! reads the same words the same way (`parseValue` in `kit/ui/kit.js`),
//! and `tests/typed.txt` holds the two to it: the tests of `param` and
//! of the page both read it. The page alone takes a multiple or a sum
//! of what is there: a host asks what some words come to and does not
//! say where the setting is.

/// The number `text` comes to for a setting in `unit` that runs from
/// `lo` to `hi`, in its own units and whether or not it is in range.
pub(crate) fn number(text: &str, unit: &str, (lo, hi): (f64, f64)) -> Option<f64> {
    let said: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == ',' { '.' } else { c })
        .flat_map(char::to_lowercase)
        .collect();
    let of_a_whole = whole(unit, lo, hi).map(|whole| ("%".to_string(), whole / 100.0));
    scales(unit)
        .into_iter()
        .chain(of_a_whole)
        .find_map(|(suffix, by)| Some(bare(said.strip_suffix(suffix.as_str())?)? * by))
        .or_else(|| match unit {
            "Hz" => note(&said),
            "kHz" => note(&said).map(|hz| hz / 1000.0),
            _ => None,
        })
}

// Rust reads "inf" and "nan" as numbers, and nobody means them.
fn bare(text: &str) -> Option<f64> {
    let digits = text.starts_with(|c: char| "+-.0123456789".contains(c));
    text.parse().ok().filter(|v: &f64| digits && v.is_finite())
}

// What may come after a number, and what it makes of it.
fn scales(unit: &str) -> Vec<(String, f64)> {
    let own = unit.to_lowercase();
    let more: &[(&str, f64)] = match unit {
        "kHz" => &[("k", 1.0), ("hz", 0.001)],
        "ms" => &[("s", 1000.0)],
        "s" => &[("ms", 0.001)],
        _ => &[],
    };
    let thousands = [("k".to_string(), 1000.0), (format!("k{own}"), 1000.0)];
    [(String::new(), 1.0), (own, 1.0)]
        .into_iter()
        .chain(more.iter().map(|(name, by)| (name.to_string(), *by)))
        .chain(thousands)
        .collect()
}

// What 100% of a setting is, where it has a whole that is natural: a
// share is of one, and so is a number of times. Half of so many
// decibels, or of the longest time there is, is nobody's meaning.
fn whole(unit: &str, lo: f64, hi: f64) -> Option<f64> {
    let share = unit.is_empty() && hi == 1.0 && (lo == 0.0 || lo == -1.0);
    (share || unit == "x").then_some(1.0)
}

// A note as its pitch in hertz, with A4 at 440 and cents after it if
// any: "a4", "c#2", "bb3+20", "c4-50ct".
fn note(said: &str) -> Option<f64> {
    let mut rest = said.chars();
    let from_c = match rest.next()? {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };
    let rest = rest.as_str();
    let (bent, rest) = match rest.chars().next()? {
        c @ ('#' | '\u{266f}') => (1, &rest[c.len_utf8()..]),
        c @ ('b' | '\u{266d}') => (-1, &rest[c.len_utf8()..]),
        _ => (0, rest),
    };
    let (below, rest) = match rest.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, rest),
    };
    let digits = rest.find(|c: char| !c.is_ascii_digit());
    let (octave, cents) = rest.split_at(digits.unwrap_or(rest.len()));
    let octave: i32 = octave.parse().ok().filter(|n| *n <= 10)?;
    let cents = match cents {
        "" => 0.0,
        cents => {
            let number = ["cents", "ct", "c"]
                .iter()
                .find_map(|word| cents.strip_suffix(word))
                .unwrap_or(cents);
            let signed = number.starts_with(['+', '-']);
            bare(number).filter(|_| signed)?
        }
    };
    let from_a4 = (below * octave - 4) * 12 + from_c + bent - 9;
    Some(440.0 * ((f64::from(from_a4) + cents / 100.0) / 12.0).exp2())
}
