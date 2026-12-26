//! How large an editor's window is, for both formats alike: the size a
//! person last left that plugin's window at, or else the size it was
//! laid out for made a little larger (`kit::opens_at`). Kept with the
//! other choices for every editor (`choices`), one size to a plugin, so
//! a new instance in any host opens as the last one was left. A host
//! that keeps a window's size of its own says so as it opens one, and
//! that size is then the one in force.
//!
//! A size is kept as it reads on a screen at 100%, and a window that
//! opens at a kept size is held to the screen it opens on: what suited
//! a desk need not fit a laptop.

use crate::choices::{self, Choice};
use kit::Info;
use std::path::Path;

type Pair = (u32, u32);

// How much of a screen a window that opens by itself may take: a host
// puts a frame and often a bar of its own round it.
const OF_THE_SCREEN: (f64, f64) = (0.96, 0.9);
// A host rounds a size its own way, and that is no choice of anyone's.
const SAME: u32 = 1;
// Nothing larger was ever a window: the file can be edited by hand.
const LARGEST: u32 = 16_384;

/// The name a plugin's size is kept by.
pub fn key(info: &Info) -> String {
    let plain = |c: char| match c.is_ascii_alphanumeric() {
        true => c.to_ascii_lowercase(),
        false => '-',
    };
    let name: String = info.name.chars().map(plain).collect();
    let mut key = format!("size.{name}");
    key.truncate(choices::LONGEST_KEY);
    key
}

fn read(value: &str) -> Option<Pair> {
    let (w, h) = value.split_once('x')?;
    let one = |v: &str| v.parse().ok().filter(|v| (1..=LARGEST).contains(v));
    Some((one(w)?, one(h)?))
}

/// One editor's window: how large it is, and what of that is to be kept.
pub struct Size {
    key: String,
    least: Pair,
    screen: Option<Pair>,
    // In real pixels: what it is at 100% times the scale.
    now: Pair,
    scale: f64,
    // The size it opened at, at 100%, while nothing has moved it.
    asked: Option<Pair>,
    // What was last kept, or what it opened at, at 100%.
    noted: Pair,
}

impl Size {
    /// The window of `info`'s plugin, for whoever is running this. The
    /// file is a few lines, and is read here because the host asks for
    /// the size at once.
    pub fn open(info: &Info) -> Self {
        Self::of(info, choices::file().as_deref(), screen())
    }

    /// The same by what `file` holds, on a screen with room for
    /// `screen`.
    pub fn of(info: &Info, file: Option<&Path>, screen: Option<Pair>) -> Self {
        let key = key(info);
        let kept = file.map_or(Vec::new(), choices::kept);
        let kept = kept.iter().find(|(name, _)| *name == key);
        let asked = kept.and_then(|(_, value)| read(value));
        let mut size = Self {
            key,
            least: info.min_size,
            screen,
            now: kit::opens_at(info.size),
            scale: 1.0,
            asked,
            noted: (0, 0),
        };
        if let Some(asked) = asked {
            size.now = size.held(asked);
        }
        size.noted = size.plain();
        size
    }

    /// The size now, in real pixels.
    pub fn now(&self) -> Pair {
        self.now
    }

    /// The smallest it may be, in real pixels.
    pub fn least(&self) -> Pair {
        let real = |v: u32| (v as f64 * self.scale) as u32;
        (real(self.least.0), real(self.least.1))
    }

    /// The host says how many real pixels there are to one at 100%:
    /// the size stays what it was at 100%, held to the screen if the
    /// window is still to be shown.
    pub fn scaled(&mut self, scale: f64) -> Pair {
        let old = std::mem::replace(&mut self.scale, scale);
        let real = |v: u32, from: f64| (v as f64 / from * scale).round() as u32;
        self.now = match self.asked {
            Some((w, h)) => self.held((real(w, 1.0), real(h, 1.0))),
            None => (real(self.now.0, old), real(self.now.1, old)),
        };
        if self.asked.is_some() {
            self.noted = self.plain();
        }
        self.now
    }

    /// The window is on the screen: from here a change of scale is a
    /// change of screen under it, and its size is the host's to hold.
    pub fn shown(&mut self) {
        self.asked = None;
    }

    /// The window was made `now` large: what to keep, where that is
    /// news.
    pub fn resized(&mut self, now: Pair) -> Option<Choice> {
        self.now = now;
        let (plain, was) = (self.plain(), self.noted);
        let near = plain.0.abs_diff(was.0) <= SAME && plain.1.abs_diff(was.1) <= SAME;
        if near || now.0 == 0 || now.1 == 0 {
            return None;
        }
        self.noted = plain;
        Some(Choice {
            key: self.key.clone(),
            value: format!("{}x{}", plain.0, plain.1),
        })
    }

    fn plain(&self) -> Pair {
        let plain = |v: u32| (v as f64 / self.scale).round() as u32;
        (plain(self.now.0), plain(self.now.1))
    }

    // Within the screen, and never under the least it may be.
    fn held(&self, size: Pair) -> Pair {
        let least = self.least();
        let (w, h) = self.screen.map_or(size, |(w, h)| {
            let part = |v: u32, of: f64| (v as f64 * of) as u32;
            let most = (part(w, OF_THE_SCREEN.0), part(h, OF_THE_SCREEN.1));
            (size.0.min(most.0), size.1.min(most.1))
        });
        (w.max(least.0), h.max(least.1))
    }
}

#[cfg(windows)]
fn screen() -> Option<Pair> {
    crate::window::screen()
}

#[cfg(not(windows))]
fn screen() -> Option<Pair> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::Role;

    const INFO: Info = Info {
        name: "Kit EQ 2",
        vendor: "kit",
        url: "",
        description: "",
        version: "0.0.0",
        clap_id: "",
        vst3_processor: [1; 4],
        vst3_controller: [2; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (800, 500),
        min_size: (600, 400),
    };

    // A window as it opens with `value` kept for it.
    fn kept(name: &str, value: &str, screen: Option<Pair>) -> Size {
        let dir = std::env::temp_dir().join(format!("kit-sizes-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(choices::FILE);
        let all = format!(r#"{{"size.kit-eq-2":"{value}","size.other":"700x700"}}"#);
        std::fs::write(&file, all).unwrap();
        let size = Size::of(&INFO, Some(&file), screen);
        let _ = std::fs::remove_dir_all(&dir);
        size
    }

    #[test]
    fn a_window_opens_at_the_size_its_plugin_was_last_left_at() {
        let standard = kit::opens_at(INFO.size);
        assert_eq!(Size::of(&INFO, None, None).now(), standard);
        for (value, opens) in [
            ("1300x900", (1300, 900)),
            // Under the least it may be, as an older build might allow.
            ("300x900", (600, 900)),
            // Not a size: as if nothing were kept.
            ("wide", standard),
            ("0x900", standard),
            ("1300x99999", standard),
        ] {
            assert_eq!(kept("last", value, None).now(), opens, "{value}");
        }
    }

    #[test]
    fn a_kept_size_is_held_to_the_screen_it_opens_on() {
        let small = Some((1000, 1000));
        let mut size = kept("held", "1300x800", small);
        assert_eq!(size.now(), (960, 800));
        // Twice the pixels to the inch: the same screen has room for
        // half as much.
        assert_eq!(size.scaled(2.0), (1200, 900));
        assert_eq!(size.least(), (1200, 800));
        // What the screen made it is not what the person chose.
        size.shown();
        assert_eq!(size.resized((1200, 900)), None);
    }

    #[test]
    fn what_a_person_makes_a_window_is_kept_as_it_reads_at_100_percent() {
        let mut size = Size::of(&INFO, None, None);
        assert_eq!(size.scaled(1.5), (1440, 900));
        size.shown();
        // The host's own echo of the size, and its rounding of it.
        assert_eq!(size.resized((1440, 900)), None);
        assert_eq!(size.resized((1441, 899)), None);
        let keep = size.resized((1800, 1200)).expect("a size to keep");
        assert_eq!((&*keep.key, &*keep.value), ("size.kit-eq-2", "1200x800"));
        assert_eq!(size.resized((1800, 1200)), None, "kept once");
        // Back where it began is a choice like any other.
        let back = size.resized((1440, 900)).expect("a size to keep");
        assert_eq!(back.value, "960x600");
        // On to another screen: the same size at 100%, and no news.
        assert_eq!(size.scaled(1.0), (960, 600));
        assert_eq!(size.resized((960, 600)), None);
    }

    #[test]
    fn a_name_of_any_length_makes_a_key_the_file_takes() {
        let info = Info {
            name: "A Name & Longer Than Any Plugin Would Want",
            ..INFO
        };
        assert!(choices::plain(&key(&info)), "{}", key(&info));
    }
}
