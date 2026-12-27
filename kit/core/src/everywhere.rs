//! A person's standing word on quality, for every DAP plugin they
//! have: that whatever an instance is set to, a render takes the full
//! path, or that playing takes the lightest or the soonest (`docs/quality.md`,
//! "Everywhere").
//!
//! It is not a setting and moves none. It is put over an instance's
//! own choices where the sound reads them (`Shared::sounding`), so the
//! host, the page, a preset and a project go on having the instance's
//! own, and have it again the moment the word is taken back. It is
//! kept in a file beside the defaults, read when an instance is made
//! and told to those already here as a default is (`Links::rule`).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// A render to a file takes the full path, whatever is chosen.
    RendersBest,
    /// Playing takes the lightest path there is. A render is never
    /// touched: As playing is then what was chosen for playing.
    PlaysLight,
    /// Playing takes the filters with the least delay, for playing
    /// through a project live. A render is never touched.
    PlaysSoon,
}

impl Rule {
    pub const ALL: [Self; 3] = [Self::RendersBest, Self::PlaysLight, Self::PlaysSoon];

    /// What it is called in its file, between instances and by a page.
    pub fn name(self) -> &'static str {
        match self {
            Self::RendersBest => "renders-best",
            Self::PlaysLight => "plays-light",
            Self::PlaysSoon => "plays-soon",
        }
    }

    pub fn called(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rule| rule.name() == name)
    }

    /// Which of the kit's settings it speaks for, by key, and the
    /// place in its list each is put at.
    pub fn puts(self) -> &'static [(&'static str, usize)] {
        match self {
            Self::RendersBest => &[("render", 0)],
            Self::PlaysLight => &[("oversampling", 1), ("played", 0)],
            // As rendered would be as late as a render is.
            Self::PlaysSoon => &[("filters", 1), ("played", 0)],
        }
    }

    // Whether it has anything to say of a block.
    fn holds(self, rendering: bool) -> bool {
        self == Self::RendersBest || !rendering
    }
}

/// Which of them hold now.
#[derive(Debug, Default)]
pub struct Everywhere {
    on: [AtomicBool; Rule::ALL.len()],
}

impl Everywhere {
    pub fn is_on(&self, rule: Rule) -> bool {
        self.on[rule as usize].load(Ordering::Acquire)
    }

    pub fn set(&self, rule: Rule, on: bool) {
        self.on[rule as usize].store(on, Ordering::Release);
    }

    /// Whether it is to be put over what an instance has chosen, for a
    /// block that is `rendering` or not.
    pub fn over(&self, rule: Rule, rendering: bool) -> bool {
        rule.holds(rendering) && self.is_on(rule)
    }

    /// Takes them as they are kept in `dir`.
    pub fn read(&self, dir: &Path) {
        for rule in Rule::ALL {
            self.set(rule, path(dir, rule).exists());
        }
    }
}

// Each is a file that is there or is not: there is nothing in one to
// be half written or misread. Not one of the defaults' own, which end
// in `.txt`.
fn path(dir: &Path, rule: Rule) -> std::path::PathBuf {
    dir.join(format!("{}.everywhere", rule.name()))
}

/// Keeps `rule` on or off for instances yet to be made.
pub fn keep(dir: &Path, rule: Rule, on: bool) -> std::io::Result<()> {
    if on {
        std::fs::create_dir_all(dir)?;
        return std::fs::write(path(dir, rule), "");
    }
    match std::fs::remove_file(path(dir, rule)) {
        Err(ex) if ex.kind() != std::io::ErrorKind::NotFound => Err(ex),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Param, filters, oversampling, play_best, render_best, render_quality};

    // What the sound gets of each choice.
    #[test]
    fn a_rule_is_over_what_an_instance_chose_and_gives_it_back() {
        const ALL: &[Param] = &[oversampling(1), play_best(2), render_quality(3), filters(4)];
        let (best, light, soon) = (Rule::RendersBest, Rule::PlaysLight, Rule::PlaysSoon);
        // 8x, As rendered, As playing for a file, and In step.
        let own = [4, 1, 1, 0];
        // (the rules on, whether rendering, what the sound is given)
        let cases: [(&[Rule], bool, [usize; 4]); 9] = [
            (&[], false, own),
            (&[], true, own),
            (&[best], true, [4, 1, 0, 0]),
            (&[light], false, [1, 0, 1, 0]),
            (&[soon], false, [4, 0, 1, 1]),
            (&[soon], true, own),
            // A render as playing is what was chosen for playing.
            (&[light], true, own),
            (&[best, light], true, [4, 1, 0, 0]),
            (&[], false, own),
        ];
        let shared = crate::Shared::new(&crate::link::tests::spec(ALL));
        for (index, choice) in own.into_iter().enumerate() {
            shared.set(index, ALL[index].normalized(choice as f64));
        }
        let (kept, scope) = (shared.values(), shared.scope());
        for (on, rendering, want) in cases {
            for rule in Rule::ALL {
                scope.links.everywhere.set(rule, on.contains(&rule));
            }
            let mut out = [0.0; 4];
            shared.sounding(&mut out, rendering);
            let got = [0, 1, 2, 3].map(|i| ALL[i].index(out[i]));
            assert_eq!(got, want, "{on:?}, rendering {rendering}");
            // What the host, the page and a save have never moves.
            assert_eq!(shared.values(), kept);
        }
    }

    // The places are the kit's lists' own: Best, Off and Light.
    #[test]
    fn what_a_rule_puts_is_what_the_kit_calls_it() {
        let named = |rule: Rule, param: Param| {
            let (_, at) = rule.puts().iter().find(|(key, _)| *key == param.key)?;
            Some(param.display(param.normalized(*at as f64)))
        };
        let cases = [
            (Rule::RendersBest, render_quality(1), Some("Best")),
            (Rule::RendersBest, render_best(1), Some("Best")),
            (Rule::PlaysLight, oversampling(1), Some("Off")),
            (Rule::PlaysLight, play_best(1), Some("Light")),
            (Rule::PlaysLight, render_best(1), None),
            (Rule::PlaysSoon, filters(1), Some("Least delay")),
        ];
        for (rule, param, want) in cases {
            assert_eq!(named(rule, param).as_deref(), want, "{}", param.key);
        }
    }

    #[test]
    fn a_rule_is_kept_until_it_is_taken_back() {
        let dir = std::env::temp_dir().join(format!("dap-everywhere-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let read = || {
            let all = Everywhere::default();
            all.read(&dir);
            Rule::ALL.map(|rule| all.is_on(rule))
        };
        assert_eq!(read(), [false; 3]);
        keep(&dir, Rule::RendersBest, false).unwrap();
        keep(&dir, Rule::RendersBest, true).unwrap();
        keep(&dir, Rule::RendersBest, true).unwrap();
        assert_eq!(read(), [true, false, false]);
        // A default for every plugin clears the plugins' own files, and
        // not this.
        crate::defaults::keep(&dir, None, "render", 1.0).unwrap();
        assert_eq!(read(), [true, false, false]);
        keep(&dir, Rule::RendersBest, false).unwrap();
        assert_eq!(read(), [false; 3]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
