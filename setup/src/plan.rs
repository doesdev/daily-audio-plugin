//! What a run of the setup will do, worked out before anything is
//! touched: the window shows it, the button says it, and the install
//! does exactly it.

use crate::pack::Carried;
use std::collections::BTreeMap;

/// What happens to one plugin.
#[derive(Debug, Clone, PartialEq)]
pub enum Will {
    /// Ticked and not there: it is put in.
    Install,
    /// Ticked and there in another version: it is replaced. The
    /// version it had, or nothing if nobody wrote it down.
    Update { from: String },
    /// Ticked, and there as carried: left as it is.
    Keep,
    /// Ticked, and a newer one is there than this setup carries:
    /// left as it is. A setup never takes a plugin backwards.
    Newer { has: String },
    /// Not ticked and there: taken out.
    Remove { had: String },
    /// Not ticked and not there.
    Nothing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: String,
    pub will: Will,
}

/// `a` against `b` as versions: number by number, a missing number
/// counting as nought, anything that is not a number as nought too.
pub fn later(a: &str, b: &str) -> std::cmp::Ordering {
    let parts = |v: &str| -> Vec<u64> {
        v.split('.')
            .map(|part| part.trim().parse().unwrap_or(0))
            .collect()
    };
    let (a, b) = (parts(a), parts(b));
    (0..a.len().max(b.len()))
        .map(|i| a.get(i).unwrap_or(&0).cmp(b.get(i).unwrap_or(&0)))
        .find(|order| order.is_ne())
        .unwrap_or(std::cmp::Ordering::Equal)
}

/// One step for every plugin the setup carries. `installed` is each
/// plugin that is there now and its version (empty if unknown);
/// `ticked` says whether a plugin is wanted. A plugin that is there
/// and that this setup does not carry is not this setup's to touch.
pub fn plan(
    carried: &[Carried],
    installed: &BTreeMap<String, String>,
    ticked: impl Fn(&str) -> bool,
) -> Vec<Step> {
    carried
        .iter()
        .map(|plugin| {
            let has = installed.get(&plugin.id);
            let will = match (ticked(&plugin.id), has) {
                (true, None) => Will::Install,
                (true, Some(has)) if has.is_empty() => Will::Update {
                    from: String::new(),
                },
                (true, Some(has)) => match later(has, &plugin.version) {
                    std::cmp::Ordering::Less => Will::Update { from: has.clone() },
                    std::cmp::Ordering::Equal => Will::Keep,
                    std::cmp::Ordering::Greater => Will::Newer { has: has.clone() },
                },
                (false, Some(had)) => Will::Remove { had: had.clone() },
                (false, None) => Will::Nothing,
            };
            Step {
                id: plugin.id.clone(),
                will,
            }
        })
        .collect()
}

/// The button's words: "Install 3, update 2, remove 1", or nothing
/// when there is nothing to do.
pub fn says(steps: &[Step]) -> Option<String> {
    let count = |want: fn(&Will) -> bool| steps.iter().filter(|step| want(&step.will)).count();
    let parts: Vec<String> = [
        ("install", count(|w| matches!(w, Will::Install))),
        ("update", count(|w| matches!(w, Will::Update { .. }))),
        ("remove", count(|w| matches!(w, Will::Remove { .. }))),
    ]
    .iter()
    .filter(|(_, n)| *n > 0)
    .map(|(verb, n)| format!("{verb} {n}"))
    .collect();
    let said = parts.join(", ");
    let mut letters = said.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::{Pack, made_of};

    #[test]
    fn versions_are_compared_number_by_number() {
        use std::cmp::Ordering::*;
        for (a, b, want) in [
            ("0.10.1", "0.9.9", Greater),
            ("0.1.3", "0.1.3", Equal),
            ("1.0", "1.0.0", Equal),
            ("0.1.2", "0.1.10", Less),
            ("", "0.0.1", Less),
        ] {
            assert_eq!(later(a, b), want, "{a} against {b}");
        }
    }

    #[test]
    fn every_case_of_ticked_and_installed_is_what_the_window_says() {
        let bytes = made_of(&[
            ("fresh", "Fresh", "1.0.0", b"a"),
            ("older", "Older", "1.2.0", b"b"),
            ("same", "Same", "0.3.3", b"c"),
            ("ahead", "Ahead", "0.4.0", b"d"),
            ("unknown", "Unknown", "0.1.0", b"e"),
            ("going", "Going", "0.5.1", b"f"),
            ("absent", "Absent", "0.1.1", b"g"),
        ]);
        let pack = Pack::read(&bytes).unwrap();
        let installed: BTreeMap<String, String> = [
            ("older", "1.1.9"),
            ("same", "0.3.3"),
            ("ahead", "0.5.0"),
            ("unknown", ""),
            ("going", "0.5.1"),
            ("not-carried", "9.9.9"),
        ]
        .iter()
        .map(|(id, version)| (id.to_string(), version.to_string()))
        .collect();
        let steps = plan(&pack.plugins, &installed, |id| {
            !["going", "absent"].contains(&id)
        });
        let wills: Vec<Will> = steps.iter().map(|step| step.will.clone()).collect();
        assert_eq!(
            wills,
            [
                Will::Install,
                Will::Update {
                    from: "1.1.9".into()
                },
                Will::Keep,
                Will::Newer {
                    has: "0.5.0".into()
                },
                Will::Update {
                    from: String::new()
                },
                Will::Remove {
                    had: "0.5.1".into()
                },
                Will::Nothing,
            ]
        );
        // What it does not carry it does not plan for.
        assert!(steps.iter().all(|step| step.id != "not-carried"));
        assert_eq!(
            says(&steps).as_deref(),
            Some("Install 1, update 2, remove 1")
        );
    }

    #[test]
    fn with_nothing_to_do_the_button_has_nothing_to_say() {
        let bytes = made_of(&[("same", "Same", "0.3.3", b"c")]);
        let pack = Pack::read(&bytes).unwrap();
        let installed = [("same".to_string(), "0.3.3".to_string())].into();
        assert_eq!(says(&plan(&pack.plugins, &installed, |_| true)), None);
        let only = plan(&pack.plugins, &BTreeMap::new(), |_| true);
        assert_eq!(says(&only).as_deref(), Some("Install 1"));
    }
}
