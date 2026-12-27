//! Kit Room's side, off the audio thread: a recorded room the page was
//! given, listened to on a thread of its own, since that takes a second
//! or two and `hear` is on the thread that draws every window the host
//! has. The page is told what was read and what to set, and sets it, so
//! that it is one step to undo. The recording itself is let go of.
//!
//! It also marks what it saves as having times to a hundredth of a
//! second, since they were once set in tenths: a song without the mark
//! has each put on the tenth it was heard at (`reopened`).

use crate::{DECAY, KitRoom, TIMES, WALLS};
use kit::level::gain_to_db;
use kit::{Hand, Parts, Plugin, Side};
use kit_dsp::{LIKENESS_LONGEST_S, Likeness, Shape, Unlike, likeness_while};
use kit_probe::pictures::unpacked;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

/// The rate the page hands a recording over at.
pub const RATE: f32 = 48_000.0;
/// The part of a project that says its times are to a hundredth.
pub const FINE: &str = "times";
// The longest name of a file that is kept.
const NAMED: usize = 120;

type Read = Result<Likeness, Unlike>;

// One being listened to.
struct Reading {
    name: String,
    stop: Arc<AtomicBool>,
    thread: JoinHandle<Read>,
}

#[derive(Default)]
pub struct Listener {
    reading: Option<Reading>,
    // Those told to stop for another, until they have.
    ending: Vec<JoinHandle<Read>>,
    // What was last read, as the page is told it.
    now: Option<Value>,
}

impl Listener {
    fn stop(&mut self) {
        if let Some(reading) = self.reading.take() {
            reading.stop.store(true, Ordering::Relaxed);
            self.ending.push(reading.thread);
        }
    }

    fn take(&mut self, said: &Value) -> Result<(), &'static str> {
        self.stop();
        let name = said["name"].as_str().unwrap_or("A recorded room");
        let name: String = name.chars().take(NAMED).collect();
        let data = said["data"].as_str().ok_or(words(Unlike::Nothing))?;
        let (data, channels) = (data.to_string(), said["channels"].as_u64().unwrap_or(1));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let stop = stop.clone();
            std::thread::Builder::new()
                .name("kit room capture".into())
                .spawn(move || {
                    let [left, right] = sides(&data, channels as usize);
                    let wanted = || !stop.load(Ordering::Relaxed);
                    likeness_while([&left, &right], RATE, TIMES, wanted)
                })
                .map_err(|_| "There was no room to listen to it in just now")?
        };
        self.reading = Some(Reading { name, stop, thread });
        Ok(())
    }

    fn say(&self, hand: &Hand, took: bool, trouble: Option<&str>) {
        let told = json!({"capture": {
            "busy": self.reading.as_ref().map(|reading| &reading.name),
            "took": took,
            "trouble": trouble,
            "now": self.now,
        }});
        hand.say(&told.to_string());
    }
}

impl Side for Listener {
    fn hear(&mut self, message: &str, hand: &Hand) {
        let Ok(mut told) = serde_json::from_str::<Value>(message) else {
            return;
        };
        let Some(said) = told.get_mut("capture").map(Value::take) else {
            return;
        };
        let mut trouble = None;
        if said["take"].is_object() {
            trouble = self.take(&said["take"]).err();
        } else if said["drop"] == true {
            self.stop();
            self.now = None;
        }
        self.say(hand, false, trouble);
    }

    fn tick(&mut self, hand: &Hand) {
        // Joined and not only let go of: one that says it is finished
        // may have a moment to go, in code a host is about to unload.
        for thread in self.ending.extract_if(.., |thread| thread.is_finished()) {
            let _ = thread.join();
        }
        let Some(reading) = self.reading.take_if(|reading| reading.thread.is_finished()) else {
            return;
        };
        match reading.thread.join().unwrap_or(Err(Unlike::NotARoom)) {
            Ok(like) => {
                self.now = Some(told(&reading.name, &like));
                self.say(hand, true, None);
            }
            Err(why) => self.say(hand, false, Some(words(why))),
        }
    }

    fn saving(&mut self, hand: &Hand) {
        if hand.keep().get(FINE).is_none() {
            hand.keep().put(FINE, b"hundredths");
        }
    }
}

impl Drop for Listener {
    // The plugin's own code may be let go of once this is: nothing of
    // it may still be running.
    fn drop(&mut self) {
        self.stop();
        for thread in self.ending.drain(..) {
            let _ = thread.join();
        }
    }
}

// What a time came to while it was set in tenths of a second.
fn in_tenths(time: &kit::Param, norm: f64) -> f64 {
    let kit::Kind::Range { lo, hi, skew, .. } = time.kind else {
        return time.plain(norm);
    };
    let value = lo + norm.clamp(0.0, 1.0).powf(skew) * (hi - lo);
    (lo + ((value - lo) / 0.1).round() * 0.1).min(hi)
}

/// A project saved while the times were set in tenths, each put on the
/// tenth it was heard at.
pub fn reopened(settings: &mut [f64], parts: &Parts) {
    if parts.get(FINE).is_some() {
        return;
    }
    for index in DECAY..DECAY + TIMES {
        if let Some(at) = settings.get_mut(index) {
            let time = &KitRoom::PARAMS[index];
            *at = time.normalized(in_tenths(time, *at));
        }
    }
}

// The first two sides of what the page sent, or the one it has twice:
// 16 bits a sample, one of each channel in turn.
fn sides(data: &str, channels: usize) -> [Vec<f32>; 2] {
    let bytes = unpacked(data).unwrap_or_default();
    let channels = channels.clamp(1, 64);
    let most = (LIKENESS_LONGEST_S * RATE) as usize;
    let all = bytes.as_chunks::<2>().0;
    [0, 1].map(|side: usize| {
        let frames = all.chunks_exact(channels).take(most);
        let one = |frame: &[[u8; 2]]| i16::from_le_bytes(frame[side.min(channels - 1)]);
        frames.map(|frame| one(frame) as f32 / 32_768.0).collect()
    })
}

fn words(why: Unlike) -> &'static str {
    match why {
        Unlike::Nothing => "There is no room in that: it is silent, or too short",
        _ => {
            "That does not die away as a room does. A sweep has to be made \
             into an impulse response first"
        }
    }
}

// What was read of theirs and what ours is to be, in the settings' own
// terms, for the page (`capture.js`).
fn told(name: &str, like: &Likeness) -> Value {
    let to = |x: f32, places: i32| {
        let by = 10f64.powi(places);
        (x as f64 * by).round() / by
    };
    let kit::Kind::Range { lo, hi, .. } = KitRoom::PARAMS[WALLS].kind else {
        unreachable!("how loud the walls are is a range");
    };
    let shape = like.room.shape.map_or(0, |shape| {
        1 + Shape::ALL.iter().position(|one| *one == shape).unwrap_or(0)
    });
    let points = like.room.decay.points();
    json!({
        "name": name,
        "size": to(100.0 * like.room.size, 0),
        "distance": to(100.0 * like.room.distance, 0),
        "predelay": to(like.predelay_ms, 0),
        "shape": shape,
        "walls": to(gain_to_db(like.room.walls), 1).clamp(lo, hi),
        "points": points.iter().map(|p| [to(p.hz, 0), to(p.secs, 2)]).collect::<Vec<_>>(),
        "late": to(like.late_ms, 0),
        "out": to(like.out, 3),
        "rung": like.rung.iter()
            .map(|r| json!([to(r.hz, 1), r.secs.map(|secs| to(secs, 3))]))
            .collect::<Vec<_>>(),
        "loud": like.loud.iter()
            .map(|l| [to(l.hz, 1), to(l.theirs, 1), to(l.ours, 1)])
            .collect::<Vec<_>>(),
    })
}
