//! Kit Meters' side off the audio thread: how the loudness went since
//! the count began and how it was spread, kept by the instance, so it
//! is whole for an editor opened when the song is over. The page says
//! what it has and is told what it lacks, so nothing piles up for an
//! editor that is shut.

use kit::{Common, Hand, Side};
use kit_dsp::{Course, Loudness, SPREAD, Stretch};
use std::fmt::Write;
use std::sync::{Arc, Mutex, PoisonError};

/// What the audio thread counted, as the side reads it.
#[derive(Clone)]
pub struct Told {
    // Which count this is, so a page knows a new one from the last
    // gone on.
    count: u32,
    course: Course,
    spread: [u32; SPREAD],
}

impl Default for Told {
    fn default() -> Self {
        Self {
            count: 0,
            course: Course::default(),
            spread: [0; SPREAD],
        }
    }
}

pub type Shared = Mutex<Told>;

/// The audio thread's own of it. The side's is made the same whenever
/// it can be without waiting: all of it each time, so a block that
/// could not get it loses nothing.
#[derive(Default)]
pub struct Teller {
    shared: Option<Arc<Shared>>,
    told: Told,
    // How many tenths of a second the meter had counted when last
    // looked at, and whether the side has yet to be told.
    tenths: usize,
    behind: bool,
    // What is held was counted by the plugin before this one, whose
    // meter is gone: it is there to be read until something is heard.
    past: bool,
}

impl Teller {
    pub fn join(&mut self, common: &Common) {
        self.shared = common.clone().downcast().ok();
        if let Some(shared) = &self.shared {
            self.told = lock(shared).clone();
            self.past = true;
        }
    }

    /// The count has begun again.
    pub fn restart(&mut self) {
        self.told.count = self.told.count.wrapping_add(1);
        self.told.course.reset();
        self.told.spread = [0; SPREAD];
        (self.tenths, self.behind, self.past) = (0, true, false);
    }

    /// The meter has heard a sample more. With the song stopped,
    /// silence is no part of how it went.
    #[inline]
    pub fn hear(&mut self, meter: &Loudness, playing: bool) {
        if meter.tenths() == self.tenths {
            return;
        }
        self.tenths = meter.tenths();
        if !playing && meter.momentary() < crate::QUIETEST {
            return;
        }
        if self.past {
            self.restart();
            self.tenths = meter.tenths();
        }
        self.told.course.hear(meter.short_term(), meter.momentary());
        self.told.spread = meter.spread();
        self.behind = true;
    }

    /// Tells the side, unless it is reading just now: then the next
    /// block does.
    pub fn tell(&mut self) {
        if !self.behind {
            return;
        }
        let Some(mut theirs) = self.shared.as_ref().and_then(|s| s.try_lock().ok()) else {
            return;
        };
        theirs.count = self.told.count;
        theirs.course.copy_from(&self.told.course);
        theirs.spread = self.told.spread;
        drop(theirs);
        self.behind = false;
    }
}

fn lock(shared: &Shared) -> std::sync::MutexGuard<'_, Told> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
pub struct Keeper(Arc<Shared>);

// What a page says it has: which count, how many tenths of a second
// its stretches are, and how many of them.
fn has(message: &str) -> Option<[u32; 3]> {
    let list = message.split_once('[')?.1.split_once(']')?.0;
    let mut numbers = list.split(',').map(|n| n.trim().parse().ok());
    let all = [numbers.next()??, numbers.next()??, numbers.next()??];
    numbers.next().is_none().then_some(all)
}

fn write_number(json: &mut String, value: f32) {
    // Writing to a string cannot fail.
    let _ = match value.is_finite() {
        true => write!(json, "{value:.1}"),
        false => write!(json, "null"),
    };
}

/// What a page that has `has` lacks of `told`, or nothing if it has it
/// all.
pub fn lacking(told: &Told, has: [u32; 3]) -> Option<String> {
    let all = told.course.all();
    let each = (told.course.each() * 10.0).round() as u32;
    let going_on = has[0] == told.count && has[1] == each && has[2] as usize <= all.len();
    if going_on && each == 1 && has[2] as usize == all.len() {
        return None;
    }
    // The last one it has may not have been whole.
    let from = match going_on {
        true => (has[2] as usize).saturating_sub(1),
        false => 0,
    };
    let mut json = format!(
        r#"{{"count":{},"each":{each},"seconds":{:.1},"from":{from},"stretches":["#,
        told.count,
        told.course.seconds(),
    );
    for (i, Stretch { low, high, moment }) in all[from.min(all.len())..].iter().enumerate() {
        json.push_str(if i > 0 { ",[" } else { "[" });
        for (k, value) in [*low, *high, *moment].into_iter().enumerate() {
            json.push_str(if k > 0 { "," } else { "" });
            write_number(&mut json, value);
        }
        json.push(']');
    }
    let _ = write!(json, r#"],"spread":{:?}}}"#, told.spread);
    Some(json)
}

impl Side for Keeper {
    fn common(&self) -> Option<Common> {
        Some(self.0.clone())
    }

    fn hear(&mut self, message: &str, hand: &Hand) {
        let has = has(message).unwrap_or_default();
        // Copied out, so the audio thread is kept from it as briefly
        // as can be.
        let told = lock(&self.0).clone();
        if let Some(json) = lacking(&told, has) {
            hand.say(&json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(tellings: usize) -> Told {
        let mut told = Told {
            count: 3,
            ..Told::default()
        };
        (0..tellings).for_each(|i| told.course.hear(-(i as f32) / 100.0, -9.0));
        told
    }

    #[test]
    fn a_page_is_told_what_it_lacks_and_no_more() {
        let from = |told: &Told, has| {
            let json = lacking(told, has)?;
            let from = json.split_once(r#""from":"#)?.1.split_once(',')?.0;
            Some((from.parse::<usize>().ok()?, json.matches("-9.0]").count()))
        };
        for (tellings, has, want) in [
            // An editor just opened has nothing, and is told it all.
            (10, [0, 0, 0], Some((0, 10))),
            // One that has some is told from the last it has.
            (10, [3, 1, 8], Some((7, 3))),
            (10, [3, 1, 10], None),
            // One of another count, or told before every two were made
            // one, starts again.
            (10, [2, 1, 10], Some((0, 10))),
            (512, [3, 1, 511], Some((0, 256))),
            // With stretches of more than one, the last may have grown.
            (513, [3, 2, 257], Some((256, 1))),
            (0, [0, 0, 0], Some((0, 0))),
            (0, [3, 1, 0], None),
        ] {
            let got = from(&told(tellings), has);
            assert_eq!(got, want, "{tellings} tellings, a page with {has:?}");
        }
    }

    #[test]
    fn silence_is_told_as_nothing_and_a_page_that_says_nonsense_is_told_it_all() {
        let mut told = Told::default();
        told.course.hear(kit_dsp::SILENT, -80.04);
        let json = lacking(&told, [9, 9, 9]).unwrap();
        assert!(
            json.contains(r#""stretches":[[null,null,-80.0]]"#),
            "{json}"
        );
        assert!(json.ends_with("0]}"));
        for (message, want) in [
            (r#"{"have":[3,1,8]}"#, Some([3, 1, 8])),
            (r#"{"have":[3,1]}"#, None),
            (r#"{"have":[3,1,8,2]}"#, None),
            (r#"{"have":[-3,1,8]}"#, None),
            ("{}", None),
            ("", None),
        ] {
            assert_eq!(has(message), want, "{message}");
        }
    }
}
