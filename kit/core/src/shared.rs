//! Settings and meters as every thread may read them: the host's
//! automation, the editor and the audio thread meet here, with no lock.

use crate::everywhere::Rule;
use crate::link::Tied;
use crate::{Calls, PRESSES, Scope, Spec};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

// What the editor has done to a setting, for the host to hear about.
pub const BEGIN: u8 = 1;
pub const SET: u8 = 2;
pub const END: u8 = 4;

pub struct Shared {
    values: Box<[AtomicU64]>,
    meters: Box<[AtomicU64]>,
    edits: Box<[AtomicU8]>,
    // How many turns take a choice from its first to its last, and
    // nought for a number: what a press of a button turns on.
    turns: Box<[u32]>,
    // Each setting one of a person's standing rules speaks for, and
    // where it puts it.
    ruled: Box<[(usize, Rule, f64)]>,
    dirty: AtomicBool,
    scope: Arc<Scope>,
}

impl Shared {
    pub fn new(spec: &Spec) -> Self {
        let scope = Arc::<Scope>::default();
        scope.know(spec);
        let puts = |rule: Rule| {
            let find = |key| spec.params.iter().position(|p| p.key == key && p.is_list());
            let put = move |&(key, at)| {
                let index = find(key)?;
                Some((index, rule, spec.params[index].normalized(at as f64)))
            };
            rule.puts().iter().filter_map(put)
        };
        Self {
            ruled: Rule::ALL.into_iter().flat_map(puts).collect(),
            values: spec
                .defaults()
                .into_iter()
                .map(|v| AtomicU64::new(v.to_bits()))
                .collect(),
            meters: spec.meters.iter().map(|_| AtomicU64::new(0)).collect(),
            edits: spec.params.iter().map(|_| AtomicU8::new(0)).collect(),
            turns: spec
                .params
                .iter()
                .map(|p| {
                    if p.is_list() {
                        p.steps().max(0) as u32
                    } else {
                        0
                    }
                })
                .collect(),
            dirty: AtomicBool::new(true),
            scope,
        }
    }

    /// The sound itself, for the runner to write and an editor to draw.
    pub fn scope(&self) -> Arc<Scope> {
        self.scope.clone()
    }

    /// What the host has asked of this instance.
    pub fn calls(&self) -> &Calls {
        &self.scope.calls
    }

    pub(crate) fn scope_ref(&self) -> &Scope {
        &self.scope
    }

    /// Setting `index`, normalized.
    pub fn value(&self, index: usize) -> Option<f64> {
        let slot = self.values.get(index)?;
        Some(f64::from_bits(slot.load(Ordering::Relaxed)))
    }

    pub fn set(&self, index: usize, norm: f64) {
        if let Some(slot) = self.values.get(index) {
            slot.store(norm.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
            self.dirty.store(true, Ordering::Release);
        }
    }

    /// From the audio thread: the host has passed on that setting
    /// `index` is now `norm`.
    pub fn passed_on(&self, index: usize, norm: f64) {
        self.set(index, norm);
        self.scope.unheard.heard(index, norm);
    }

    /// From the audio thread, once a block of `frames`, after what the
    /// host passed on (`Unheard::pass`).
    pub fn catch_up(&self, frames: usize) {
        self.scope.unheard.pass(self, frames);
    }

    /// Off the audio thread, as the sound is made ready to run: it
    /// starts from whatever was changed while it was not.
    pub fn start_from_unheard(&self) {
        self.scope.unheard.put_in(self);
    }

    /// Every setting. Allocates: not for the audio thread.
    pub fn values(&self) -> Vec<f64> {
        (0..self.values.len())
            .filter_map(|i| self.value(i))
            .collect()
    }

    /// Every setting into `out`, with no allocation.
    pub fn snapshot(&self, out: &mut [f64]) {
        for (slot, o) in self.values.iter().zip(out) {
            *o = f64::from_bits(slot.load(Ordering::Relaxed));
        }
    }

    /// Every setting as the sound is to have it, for a block that is
    /// `rendering` to a file or not: the instance's own, with a
    /// person's standing word on quality over them
    /// (`crate::everywhere`). No allocation.
    pub fn sounding(&self, out: &mut [f64], rendering: bool) {
        self.snapshot(out);
        for &(index, rule, norm) in &self.ruled {
            if self.scope.links.everywhere.over(rule, rendering)
                && let Some(o) = out.get_mut(index)
            {
                *o = norm;
            }
        }
    }

    pub fn set_all(&self, values: &[f64]) {
        for (i, &v) in values.iter().enumerate() {
            self.set(i, v);
        }
    }

    /// From the audio thread: MIDI controller `cc` moved to `value`, 0
    /// to 127. The setting that has learned it, if any, follows, and
    /// the host hears of it as it would of a move in the editor. A
    /// choice that is worked by a press goes on to its next one as the
    /// controller is pressed, and round, and waits while it is let go.
    pub fn controller(&self, cc: u8, value: u8) {
        let pressed = self.scope.learn.pressed(cc, value);
        let Some(index) = self
            .scope
            .learn
            .heard(cc)
            .filter(|&i| i < self.values.len())
        else {
            return;
        };
        let turns = self.turns[index];
        if turns == 0 || !self.scope.learn.presses(index) {
            self.set(index, f64::from(value.min(127)) / 127.0);
        } else if pressed {
            let last = f64::from(turns);
            let now = (self.value(index).unwrap_or(0.0) * last).round();
            self.set(index, if now >= last { 0.0 } else { (now + 1.0) / last });
        } else {
            return;
        }
        self.edit(index, BEGIN | SET | END);
    }

    /// The controller each setting has learned, for saving, with
    /// `PRESSES` where a press of it turns the setting over.
    pub fn learnt(&self) -> Vec<Option<u8>> {
        (0..self.values.len())
            .map(|i| self.scope.learn.bound(i))
            .collect()
    }

    /// Puts back what was saved.
    pub fn set_learnt(&self, ccs: &[Option<u8>]) {
        for (index, &cc) in ccs.iter().enumerate() {
            self.scope.learn.bind(index, cc.map(|cc| cc & !PRESSES));
            self.scope
                .learn
                .press(index, cc.is_some_and(|cc| cc & PRESSES != 0));
        }
    }

    /// How each setting is linked, for saving.
    pub fn links(&self) -> Vec<Tied> {
        (0..self.values.len())
            .map(|i| self.scope.links.tied(i))
            .collect()
    }

    /// Puts back what was saved.
    pub fn set_links(&self, ties: &[Tied]) {
        for (index, &tie) in ties.iter().enumerate() {
            self.scope.links.set_tied(index, tie);
        }
    }

    /// Whether a setting moved since this was last asked.
    pub fn take_dirty(&self) -> bool {
        self.dirty.swap(false, Ordering::Acquire)
    }

    /// From the editor: part of a gesture on setting `index`.
    pub fn edit(&self, index: usize, what: u8) {
        if let Some(slot) = self.edits.get(index) {
            slot.fetch_or(what, Ordering::AcqRel);
        }
        // A control taken hold of and not yet let go: whoever watches
        // knows, so the plugin is not started again mid-drag.
        match (what & BEGIN != 0, what & END != 0) {
            (true, false) => self.scope.hold(true),
            (false, true) => self.scope.hold(false),
            _ => {}
        }
    }

    /// The gestures on setting `index` since last asked.
    pub fn take_edit(&self, index: usize) -> u8 {
        self.edits
            .get(index)
            .map_or(0, |slot| slot.swap(0, Ordering::AcqRel))
    }

    pub fn meter(&self, index: usize) -> f64 {
        self.meters
            .get(index)
            .map_or(0.0, |m| f64::from_bits(m.load(Ordering::Relaxed)))
    }

    pub fn set_meter(&self, index: usize, value: f64) {
        if let Some(slot) = self.meters.get(index) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn meters(&self) -> usize {
        self.meters.len()
    }
}
