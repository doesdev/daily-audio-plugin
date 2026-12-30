//! The sound of another plugin of ours, wherever in the project it is,
//! for the picture of an equaliser: how loud it goes out at each pitch.
//!
//! It is read as Kit Introspect reads one (`kit::look`), from memory
//! the other writes to for as long as it is asked to, so nothing is
//! routed and neither sounds or costs any different to the host.

use crate::lasting::Lasting;
use crate::pitches::{Pitches, reach};
use kit::beside::Other;
use kit::look::{HELD, Look};
use kit::{Links, Named, Pair};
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
    sound: Lasting,
    levels: Vec<i32>,
    // Of its own: the two may be at rates of their own.
    pitches: Pitches,
}

impl Beside {
    /// What the page is told of the instance `whose`: who it is and,
    /// once it has answered, how loud it is at each pitch as `Pitches`
    /// has it, `finely` or not, and each of its two parts where the sound
    /// is told as a `pair`. One that a project was saved with and
    /// that is not here is said by what it went by. `None` for nobody,
    /// which lets go of whoever it was.
    pub(crate) fn told(
        &mut self,
        whose: Option<Other>,
        links: &Links,
        finely: bool,
        pair: Option<Pair>,
    ) -> Option<Value> {
        let uid = whose.as_ref().map_or(0, |other| other.uid);
        if uid != self.uid {
            *self = Self {
                uid,
                look: (uid != 0).then(|| Look::at(uid)).flatten(),
                ..Self::default()
            };
        }
        if uid == 0 {
            let Named {
                name,
                track,
                plugin,
            } = whose?.named;
            let went_by = json!({ "called": name, "track": track, "name": plugin });
            return Some(json!({ "peer": "0", "away": went_by }));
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
        let whole = reach(rate, finely);
        // Less than it keeps, so that what is read is not written over
        // meanwhile.
        self.sound
            .more(head, whole, HELD / 4 * 3, |n, [left, right]| {
                left.resize(n, 0.0);
                right.resize(n, 0.0);
                look.read(head - n as u64, n, |i, frame| {
                    (left[i], right[i]) = (frame[2], frame[3]);
                })
            });
        self.pitches.finely(finely);
        let [left, right] = match grew.elapsed() < STOPS {
            true => self.sound.last(whole),
            false => [&[][..]; 2],
        };
        self.pitches.levels(rate, left, right, &mut self.levels);
        let mut told = json!({ "peer": who, "levels": self.levels });
        if let Some(pair) = pair {
            told["parted"] = json!(self.pitches.pair(rate, left, right, pair));
        }
        Some(told)
    }
}
