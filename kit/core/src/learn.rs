//! MIDI learn: which controller moves which setting. A person asks a
//! setting to learn, moves a knob on their hardware, and from then on
//! that knob is that setting. The editor asks, the audio thread hears
//! the controller and binds it, and neither waits for the other.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI16, AtomicI32, AtomicU64, Ordering};

/// How many settings can each have a controller.
pub const LEARNABLE: usize = 512;

/// Beside a controller's number, in what is saved: a press of it turns
/// the setting over, where without it the setting follows.
pub const PRESSES: u8 = 0x80;

const NONE: i16 = -1;

/// Which settings have a controller: each one's index, and what
/// `Learn::bound` says of it.
pub type Map = Vec<(usize, u8)>;

pub struct Learn {
    // The controller of each setting, by the setting's index.
    ccs: Box<[AtomicI16]>,
    // Which settings a press turns over, by the setting's index, and
    // which controllers are held down now.
    presses: Box<[AtomicBool]>,
    held: [AtomicBool; 128],
    // The setting waiting for a controller to be moved.
    waiting: AtomicI32,
    // What a new instance starts with, as last read or kept here: for
    // an editor to say, and never the audio thread's.
    starts: Mutex<Map>,
    // Moves whenever anything above does, for an editor to notice.
    version: AtomicU64,
}

impl Default for Learn {
    fn default() -> Self {
        Self {
            ccs: (0..LEARNABLE).map(|_| AtomicI16::new(NONE)).collect(),
            presses: (0..LEARNABLE).map(|_| AtomicBool::new(false)).collect(),
            held: [const { AtomicBool::new(false) }; 128],
            waiting: AtomicI32::new(-1),
            starts: Mutex::default(),
            version: AtomicU64::new(0),
        }
    }
}

impl Learn {
    fn changed(&self) {
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    /// From the editor: setting `index` takes the next controller that
    /// moves, or with `None` nothing is waiting any more.
    pub fn listen(&self, index: Option<usize>) {
        let waiting = index.filter(|&i| i < LEARNABLE).map_or(-1, |i| i as i32);
        self.waiting.store(waiting, Ordering::Release);
        self.changed();
    }

    /// The setting waiting for a controller.
    pub fn waiting(&self) -> Option<usize> {
        usize::try_from(self.waiting.load(Ordering::Acquire)).ok()
    }

    /// The controller setting `index` answers to.
    pub fn cc(&self, index: usize) -> Option<u8> {
        let cc = self.ccs.get(index)?.load(Ordering::Relaxed);
        u8::try_from(cc).ok()
    }

    /// The same, with `PRESSES` where a press turns the setting over.
    pub fn bound(&self, index: usize) -> Option<u8> {
        let press = if self.presses(index) { PRESSES } else { 0 };
        Some(self.cc(index)? | press)
    }

    /// Whether a press of its controller turns setting `index` over: a
    /// button that sends its number only while it is held would else
    /// have a switch on only while it is held.
    pub fn presses(&self, index: usize) -> bool {
        self.presses
            .get(index)
            .is_some_and(|slot| slot.load(Ordering::Relaxed))
    }

    /// From the editor: whether a press of its controller turns setting
    /// `index` over, or the setting follows it. It stays as it is when
    /// another controller is learned, and goes with the last one.
    pub fn press(&self, index: usize, on: bool) {
        if let Some(slot) = self.presses.get(index) {
            slot.store(on, Ordering::Relaxed);
            self.changed();
        }
    }

    /// Every setting that has a controller, with it.
    pub fn map(&self) -> Map {
        let bound = |at| Some((at, self.bound(at)?));
        (0..self.ccs.len()).filter_map(bound).collect()
    }

    /// Has these settings follow these controllers, and no other
    /// setting any.
    pub fn take(&self, map: &[(usize, u8)]) {
        (0..self.ccs.len())
            .filter(|&at| self.cc(at).is_some())
            .for_each(|at| self.bind(at, None));
        for &(at, cc) in map {
            self.bind(at, Some(cc & !PRESSES));
            self.press(at, cc & PRESSES != 0);
        }
    }

    /// What a new instance starts with.
    pub fn starts(&self) -> Map {
        self.starts.lock().map_or(Map::new(), |map| map.clone())
    }

    pub fn start_with(&self, map: Map) {
        if let Ok(mut starts) = self.starts.lock() {
            *starts = map;
        }
        self.changed();
    }

    /// From the audio thread, before `heard`: whether `value` is the
    /// moment controller `cc` is pressed.
    pub fn pressed(&self, cc: u8, value: u8) -> bool {
        let down = value >= 64;
        self.held
            .get(usize::from(cc))
            .is_some_and(|held| !held.swap(down, Ordering::Relaxed) && down)
    }

    /// Binds setting `index` to `cc`, or frees it with `None`. A
    /// controller moves one setting: binding it takes it from any other.
    pub fn bind(&self, index: usize, cc: Option<u8>) {
        if index >= LEARNABLE {
            return;
        }
        let cc = cc.filter(|&cc| cc < 128).map_or(NONE, i16::from);
        for (at, slot) in self.ccs.iter().enumerate() {
            if at == index {
                slot.store(cc, Ordering::Relaxed);
            } else if cc != NONE && slot.load(Ordering::Relaxed) == cc {
                slot.store(NONE, Ordering::Relaxed);
            }
        }
        if cc == NONE {
            self.presses[index].store(false, Ordering::Relaxed);
        }
        self.changed();
    }

    /// From the audio thread: controller `cc` moved. If a setting was
    /// waiting, it is bound. The setting the controller now moves, if
    /// any. Never allocates, locks or waits.
    pub fn heard(&self, cc: u8) -> Option<usize> {
        if cc >= 128 {
            return None;
        }
        let waiting = self.waiting.swap(-1, Ordering::AcqRel);
        if let Ok(index) = usize::try_from(waiting) {
            self.bind(index, Some(cc));
        }
        self.ccs
            .iter()
            .position(|slot| slot.load(Ordering::Relaxed) == i16::from(cc))
    }

    /// Moves whenever a binding or what is waiting changes.
    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_waiting_setting_takes_the_next_controller_and_keeps_it() {
        let learn = Learn::default();
        assert_eq!(learn.heard(74), None);

        learn.listen(Some(3));
        assert_eq!(learn.waiting(), Some(3));
        assert_eq!(learn.heard(74), Some(3));

        // Bound, no longer waiting, and it answers from now on.
        assert_eq!(learn.waiting(), None);
        assert_eq!(learn.cc(3), Some(74));
        assert_eq!(learn.heard(74), Some(3));
        assert_eq!(learn.heard(75), None);
    }

    #[test]
    fn a_controller_moves_one_setting_and_a_setting_can_be_freed() {
        let learn = Learn::default();
        learn.bind(1, Some(20));
        learn.bind(2, Some(20));

        assert_eq!((learn.cc(1), learn.cc(2)), (None, Some(20)));
        learn.bind(2, None);
        assert_eq!(learn.heard(20), None);
    }

    #[test]
    fn a_press_is_kept_for_the_next_controller_and_goes_with_the_last() {
        let learn = Learn::default();
        learn.bind(1, Some(20));
        learn.press(1, true);
        assert_eq!(learn.bound(1), Some(20 | PRESSES));

        learn.listen(Some(1));
        learn.heard(21);
        assert_eq!(
            (learn.cc(1), learn.bound(1)),
            (Some(21), Some(21 | PRESSES))
        );
        learn.bind(1, None);
        learn.bind(1, Some(21));
        assert_eq!(learn.bound(1), Some(21));
    }

    #[test]
    fn a_press_is_the_moment_it_goes_down() {
        let learn = Learn::default();
        let cases = [
            (127, true),
            (127, false),
            (100, false),
            (0, false),
            (64, true),
        ];
        for (value, want) in cases {
            assert_eq!(learn.pressed(20, value), want, "{value}");
        }
        assert!(!learn.pressed(200, 127));
    }

    #[test]
    fn asking_can_be_taken_back_and_every_change_is_noticed() {
        let learn = Learn::default();
        let before = learn.version();
        learn.listen(Some(0));
        learn.listen(None);

        assert_eq!(learn.heard(1), None);
        assert_eq!(learn.cc(0), None);
        assert!(learn.version() > before);
    }

    #[test]
    fn what_cannot_be_a_setting_or_a_controller_is_left_alone() {
        let learn = Learn::default();
        learn.listen(Some(LEARNABLE));
        learn.bind(LEARNABLE, Some(1));
        learn.bind(0, Some(200));

        assert_eq!(learn.waiting(), None);
        assert_eq!(learn.cc(0), None);
        assert_eq!(learn.heard(200), None);
    }
}
