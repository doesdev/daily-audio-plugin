//! The sound of another plugin of ours, wherever in the project it is,
//! for the picture of an equaliser: how loud it goes out at each pitch.
//!
//! It is read as Kit Introspect reads one (`kit::look`), from memory
//! the other writes to for as long as it is asked to, so nothing is
//! routed and neither sounds or costs any different to the host.

use crate::pitches::Pitches;
use kit::look::{HELD, Look};
use kit::{Links, long_for};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

// How often one that is here is asked to stay, and one that has not
// answered is asked again: what one says to another may be lost.
const STAYS: Duration = Duration::from_secs(1);
const ANSWERS: Duration = Duration::from_millis(250);
// How long nothing new may be written before it is taken to be silent.
const STOPS: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(crate) struct Beside {
    uid: u64,
    look: Option<Look>,
    asked: Option<Instant>,
    // How much it had written, and when that was last seen to grow.
    written: Option<(u64, Instant)>,
    sound: [Vec<f32>; 2],
    levels: Vec<i32>,
    // Of its own: the two may be at rates of their own.
    pitches: Pitches,
}

impl Beside {
    /// What the page is told of the instance `uid`: who it is and, once
    /// it has answered, how loud it is at each pitch as `Pitches` has
    /// it. `None` for nobody, which lets go of whoever it was.
    pub(crate) fn told(&mut self, uid: u64, links: &Links) -> Option<Value> {
        if uid != self.uid {
            *self = Self {
                uid,
                look: (uid != 0).then(|| Look::at(uid)).flatten(),
                ..Self::default()
            };
        }
        if uid == 0 {
            return None;
        }
        let who = uid.to_string();
        let Some(look) = &self.look else {
            return Some(json!({ "peer": who }));
        };
        let waits = if look.here() { STAYS } else { ANSWERS };
        if self.asked.is_none_or(|at| at.elapsed() >= waits) {
            self.asked = Some(Instant::now());
            look.go_on();
            links.have_look(uid);
        }
        let rate = look.rate();
        if !look.here() || rate <= 0.0 {
            return Some(json!({ "peer": who }));
        }
        let head = look.written();
        let grew = match self.written {
            Some((was, at)) if was == head => at,
            _ => Instant::now(),
        };
        self.written = Some((head, grew));
        let long = long_for(rate);
        // Less than it keeps, so that what is read is not written over
        // meanwhile: at the highest rates the oldest of it is left out.
        let there = (long.min(HELD / 4 * 3) as u64).min(head) as usize;
        for side in &mut self.sound {
            side.clear();
            side.resize(long, 0.0);
        }
        if grew.elapsed() < STOPS {
            let [left, right] = &mut self.sound;
            let whole = look.read(head - there as u64, there, |i, frame| {
                left[long - there + i] = frame[2];
                right[long - there + i] = frame[3];
            });
            // Nothing half read is shown: what it was stands.
            if !whole && !self.levels.is_empty() {
                return Some(json!({ "peer": who, "levels": self.levels }));
            }
        }
        let [left, right] = &self.sound;
        self.pitches.levels(rate, left, right, &mut self.levels);
        Some(json!({ "peer": who, "levels": self.levels }))
    }
}
