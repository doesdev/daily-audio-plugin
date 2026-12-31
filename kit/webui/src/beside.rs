//! The sounds of other plugins of ours, wherever in the project they are,
//! for the picture of an equaliser: how loud each goes out at each pitch.
//!
//! Each is read as Kit Introspect reads one (`kit::look`), from memory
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

/// Whoever is beside the sound, each with what has been read of it.
#[derive(Default)]
pub(crate) struct Besides(Vec<Beside>);

impl Besides {
    /// What the page is told of each of `whose`, in their order, as
    /// `Beside::told` has it. Those no longer among them are let go of.
    pub(crate) fn told(
        &mut self,
        whose: Vec<Other>,
        links: &Links,
        finely: bool,
        pair: Option<Pair>,
    ) -> Vec<Value> {
        let mut had = std::mem::take(&mut self.0);
        whose
            .into_iter()
            .map(|other| {
                // One that was here goes on from what it had, wherever it
                // now stands among them.
                let same = |one: &Beside| one.uid == other.uid && one.uid != 0;
                let mut one = match had.iter().position(same) {
                    Some(at) => had.swap_remove(at),
                    None => Beside::of(other.uid),
                };
                let told = one.told(other, links, finely, pair);
                self.0.push(one);
                told
            })
            .collect()
    }
}

#[derive(Default)]
struct Beside {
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
    fn of(uid: u64) -> Self {
        Self {
            uid,
            look: (uid != 0).then(|| Look::at(uid)).flatten(),
            ..Self::default()
        }
    }

    // What the page is told of it: who it is and, once it has answered, how
    // loud it is at each pitch as `Pitches` has it, `finely` or not, and
    // each of its two parts where the sound is told as a `pair`. One that a
    // project was saved with and that is not here is said by what it went
    // by.
    fn told(&mut self, whose: Other, links: &Links, finely: bool, pair: Option<Pair>) -> Value {
        let uid = self.uid;
        if uid == 0 {
            let Named {
                name,
                track,
                plugin,
            } = whose.named;
            let went_by = json!({ "called": name, "track": track, "name": plugin });
            return json!({ "peer": "0", "away": went_by });
        }
        let who = uid.to_string();
        let Some(look) = &self.look else {
            return json!({ "peer": who });
        };
        let waits = if look.here() { STAYS } else { ANSWERS };
        if self.asked.is_none_or(|at| at.elapsed() >= waits) {
            self.asked = Some(Instant::now());
            look.go_on();
            links.have_look(uid);
        }
        let rate = look.rate();
        if !look.here() || rate <= 0.0 {
            return json!({ "peer": who });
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
        told
    }
}
