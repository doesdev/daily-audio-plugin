//! What has been changed and the sound has not been told of yet.
//!
//! In VST3 a setting moved in the editor goes to the host, and comes
//! back to the processor with the next block of sound. With no sound
//! running there is no next block: no audio device, a track the host
//! has put to sleep, a plugin it has not started. The editor shows
//! the new value and the processor, which is what saves, has the old
//! one. So whoever hears of a change writes it down here as well, and
//! it is what is saved until the sound has caught up.

use crate::{Shared, Spec};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// How long the host is given to pass a change on once sound runs.
const PATIENCE: f32 = 0.5;
const RATE: f32 = 48_000.0;

// What a row holds, over how much sound has gone by since.
const EDITED: u32 = 1 << 31;
const TOLD: u32 = 1 << 30;
const ANSWERED: u32 = 1 << 29;
const AGE: u32 = ANSWERED - 1;

#[derive(Default)]
struct Row {
    value: AtomicU64,
    state: AtomicU32,
}

#[derive(Default)]
pub struct Unheard {
    rows: OnceLock<Box<[Row]>>,
    // Whether there may be any: what a block looks at first.
    any: AtomicBool,
}

impl Unheard {
    pub(crate) fn know(&self, spec: &Spec) {
        let _ = self
            .rows
            .set(spec.params.iter().map(|_| Row::default()).collect());
    }

    fn rows(&self) -> &[Row] {
        self.rows.get().map_or(&[], |rows| rows)
    }

    fn waiting(&self) -> impl Iterator<Item = (usize, f64)> {
        let row = |(i, row): (usize, &Row)| {
            let is = row.state.load(Ordering::Acquire) != 0;
            is.then(|| (i, f64::from_bits(row.value.load(Ordering::Relaxed))))
        };
        self.rows().iter().enumerate().filter_map(row)
    }

    fn write(&self, row: &Row, norm: f64, kind: u32) {
        let norm = norm.clamp(0.0, 1.0);
        row.value.store(norm.to_bits(), Ordering::Relaxed);
        row.state.store(kind, Ordering::Release);
        self.any.store(true, Ordering::Release);
    }

    /// From the editor: setting `index` has been moved to `norm`.
    pub fn edited(&self, index: usize, norm: f64) {
        if let Some(row) = self.rows().get(index) {
            self.write(row, norm, EDITED);
        }
    }

    /// From the host, on its own thread: setting `index` is at `norm`.
    /// It says so of an edit it has just been given too, and that one
    /// stands.
    pub fn told(&self, index: usize, norm: f64) {
        let Some(row) = self.rows().get(index) else {
            return;
        };
        let edited = row.state.load(Ordering::Acquire) & EDITED != 0;
        if !(edited && row.value.load(Ordering::Relaxed) == norm.to_bits()) {
            self.write(row, norm, TOLD);
        }
    }

    /// From the audio thread: the host has passed `norm` on.
    pub(crate) fn heard(&self, index: usize, norm: f64) {
        let Some(row) = self.rows().get(index) else {
            return;
        };
        let was = row.state.load(Ordering::Acquire);
        if was == 0 {
            return;
        }
        let same = row.value.load(Ordering::Relaxed) == norm.clamp(0.0, 1.0).to_bits();
        // Another value is an earlier step of the same drag, or the
        // host knowing better: the time that goes by says which.
        let now = if same { 0 } else { was | ANSWERED };
        // One changed meanwhile is a newer edit, and waits its turn.
        let _ = row
            .state
            .compare_exchange(was, now, Ordering::AcqRel, Ordering::Relaxed);
    }

    /// From the audio thread, once a block of `frames`, after what the
    /// host passed on: what has waited long enough is settled. An edit
    /// the host never spoke of is taken as it stands, so the sound is
    /// what the editor shows; one it answered with another value is
    /// let go, as is what the host only told the editor. Never
    /// allocates, locks or waits.
    pub(crate) fn pass(&self, shared: &Shared, frames: usize) {
        if !self.any.swap(false, Ordering::AcqRel) {
            return;
        }
        let rate = match shared.scope_ref().rate() {
            rate if rate > 0.0 => rate,
            _ => RATE,
        };
        let long = ((PATIENCE * rate) as u32).min(AGE);
        let frames = (frames as u64).min(u64::from(long)) as u32;
        let mut left = false;
        for (i, row) in self.rows().iter().enumerate() {
            let was = row.state.load(Ordering::Acquire);
            if was == 0 {
                continue;
            }
            let age = (was & AGE) + frames;
            let over = age >= long;
            let now = if over { 0 } else { was & !AGE | age };
            let value = f64::from_bits(row.value.load(Ordering::Relaxed));
            let settled = row
                .state
                .compare_exchange(was, now, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok();
            left |= !over || !settled;
            if over && settled && was & EDITED != 0 && was & ANSWERED == 0 {
                shared.set(i, value);
            }
        }
        if left {
            self.any.store(true, Ordering::Release);
        }
    }

    /// Lays what waits over `values`, for saving.
    pub(crate) fn over(&self, values: &mut [f64]) {
        for (i, norm) in self.waiting() {
            if let Some(value) = values.get_mut(i) {
                *value = norm;
            }
        }
    }

    /// As the sound is made ready to run: it starts from what waits.
    pub(crate) fn put_in(&self, shared: &Shared) {
        self.waiting().for_each(|(i, norm)| shared.set(i, norm));
    }

    /// Other settings have been loaded: nothing from before counts.
    pub(crate) fn forget(&self) {
        self.rows()
            .iter()
            .for_each(|row| row.state.store(0, Ordering::Release));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Info, Keep, Param, Role, range, state};

    const BLOCK: usize = 512;
    const INFO: Info = Info {
        name: "",
        vendor: "",
        url: "",
        description: "",
        version: "",
        clap_id: "a.b",
        vst3_processor: [0; 4],
        vst3_controller: [1; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1, 1),
        min_size: (1, 1),
    };
    const PARAMS: &[Param] = &[range(0, "mix", "Mix", "", (0.0, 1.0, 0.5), "")];
    const SPEC: Spec = Spec {
        info: &INFO,
        params: PARAMS,
        own: PARAMS.len(),
        sender: false,
        meters: &[],
        assets: &[],
        themes: &[],
        key_in: 0,
        keys: 0,
        category: crate::Category::Other,
        reopened: |_, _| {},
        try_out: |_, _| None,
        carries: None,
    };

    fn shared() -> Shared {
        Shared::new(&SPEC)
    }

    fn unheard(shared: &Shared) -> &Unheard {
        &shared.scope_ref().unheard
    }

    // Longer than the host is given, a block at a time.
    fn play(shared: &Shared) {
        let blocks = (PATIENCE * RATE) as usize / BLOCK + 2;
        (0..blocks).for_each(|_| shared.catch_up(BLOCK));
    }

    fn saved(shared: &Shared) -> Vec<f64> {
        let bytes = state::save(&SPEC, shared, &Keep::new(|_| None));
        state::load(&SPEC, |_| None, &bytes)
            .expect("a state")
            .values
    }

    #[test]
    fn what_was_changed_is_saved_though_no_sound_has_run() {
        for by_host in [false, true] {
            let shared = shared();
            match by_host {
                true => unheard(&shared).told(0, 0.75),
                false => unheard(&shared).edited(0, 0.75),
            }
            assert_eq!(saved(&shared)[0], 0.75, "by the host: {by_host}");
        }
    }

    #[test]
    fn what_the_host_does_settles_what_the_sound_ends_on() {
        // (what happens after an edit to 0.75, what it ends on)
        type Then = fn(&Shared);
        let before = shared().value(0).unwrap();
        let cases: [(&str, Then, f64); 5] = [
            ("nothing is passed on", |_| {}, 0.75),
            ("the edit is passed on", |s| pass_on(s, 0.75), 0.75),
            (
                "an earlier step of the drag, then the edit",
                |s| {
                    pass_on(s, 0.5);
                    pass_on(s, 0.75);
                },
                0.75,
            ),
            ("the host knows better", |s| pass_on(s, 0.25), 0.25),
            (
                "the host tells the editor otherwise",
                |s| unheard(s).told(0, 0.25),
                before,
            ),
        ];
        for (what, then, want) in cases {
            let shared = shared();
            unheard(&shared).edited(0, 0.75);
            then(&shared);
            play(&shared);
            assert_eq!(shared.value(0), Some(want), "{what}");
            assert_eq!(saved(&shared)[0], want, "saved: {what}");
        }
    }

    // As the processor does with what a block brings.
    fn pass_on(shared: &Shared, norm: f64) {
        shared.passed_on(0, norm);
        shared.catch_up(BLOCK);
    }

    #[test]
    fn a_host_that_repeats_an_edit_to_the_editor_does_not_undo_it() {
        let shared = shared();
        unheard(&shared).edited(0, 0.75);
        unheard(&shared).told(0, 0.75);
        play(&shared);
        assert_eq!(shared.value(0), Some(0.75));
    }

    #[test]
    fn a_drag_is_not_run_ahead_of_while_the_host_passes_it_on() {
        let shared = shared();
        let before = shared.value(0);
        unheard(&shared).edited(0, 0.75);
        shared.catch_up(BLOCK);
        assert_eq!(shared.value(0), before, "the host has its chance first");
    }

    #[test]
    fn sound_that_starts_has_what_was_changed_before_it() {
        let shared = shared();
        unheard(&shared).edited(0, 0.75);
        shared.start_from_unheard();
        assert_eq!(shared.value(0), Some(0.75));
    }

    #[test]
    fn a_project_loaded_after_an_edit_is_what_counts() {
        let (shared, keep) = (shared(), Keep::new(|_| None));
        let bytes = state::save(&SPEC, &shared, &keep);
        let before = saved(&shared);
        unheard(&shared).edited(0, 0.75);
        let loaded = state::load(&SPEC, |_| None, &bytes).expect("a state");
        state::take(&shared, &keep, loaded);
        play(&shared);
        assert_eq!(saved(&shared), before);
    }
}
