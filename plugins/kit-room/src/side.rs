//! Kit Room's side, off the audio thread: a recorded room the page was
//! given, listened to on a thread of its own, since that takes some
//! seconds and `hear` is on the thread that draws every window the host
//! has. The page is told what was read and what to set, and sets it, so
//! that it is one step to undo.
//!
//! Of the recording its first echoes are kept, a fifth of a second at
//! most, as a part of the project (`FirstEchoes`), and the rest is let
//! go of. There is room for the last few, and a setting says which is
//! played, so an undo, or A after B, has the echoes that went with it.
//!
//! It works out the line the page draws, too: how long the room really
//! rings at every pitch across the picture, which goes by filters the
//! page does not have.
//!
//! It also marks what it saves as having times to a hundredth of a
//! second, since they were once set in tenths: a song without the mark
//! has each put on the tenth it was heard at (`reopened`).

use crate::{DECAY, ECHOES, KitRoom, TIMES, WALLS, room_of};
use kit::level::gain_to_db;
use kit::{Carries, Hand, Parts, Plugin, Side};
use kit_dsp::{
    Decay, ECHOES_RATE, FirstEchoes, LIKENESS_LONGEST_S, Likeness, Reverb, Room, Shape, Style,
    Unlike, likeness_while,
};
use kit_probe::pictures::unpacked;
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

/// The rate the page hands a recording over at.
pub const RATE: f32 = 48_000.0;
/// The part of a project that says its times are to a hundredth.
pub const FINE: &str = "times";
/// How many recordings' echoes are kept at once.
pub const ROOMS: usize = 4;
// What the name of a part starts with that is one's.
const ECHO: &str = "echoes-";
// The part that says which of them is played, for a preset to carry
// that one and no other.
const PLAYED: &str = "played";
// The longest name of a file that is kept.
const NAMED: usize = 120;
// How many ways they have stood are held for an undo to go back to.
const STOOD: usize = 64;

/// How many pitches the line is worked out at, evenly across the
/// picture from the first of these to the last.
pub const LINE: usize = 241;
pub const ACROSS: (f32, f32) = (20.0, 20_000.0);

fn part(at: usize) -> String {
    format!("{ECHO}{}", at + 1)
}

// A recording as it is kept: how long the words are, what was read of it
// as the page is told it, and its echoes.
fn written(now: &Value, echoes: &FirstEchoes) -> Vec<u8> {
    let words = now.to_string().into_bytes();
    let mut out = (words.len() as u32).to_le_bytes().to_vec();
    out.extend(words);
    out.extend(echoes.bytes());
    out
}

fn split(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let (len, rest) = bytes.split_first_chunk::<4>()?;
    rest.split_at_checked(u32::from_le_bytes(*len) as usize)
}

fn words_of(bytes: &[u8]) -> Option<Value> {
    let (words, echoes) = split(bytes)?;
    FirstEchoes::read(echoes)?;
    serde_json::from_slice(words).ok()
}

/// What the audio thread reads of the parts: each recording's echoes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rooms([Option<FirstEchoes>; ROOMS]);

impl Rooms {
    pub fn read(parts: &Parts) -> Self {
        Self(std::array::from_fn(|at| {
            FirstEchoes::read(split(parts.get(&part(at))?)?.1)
        }))
    }

    /// The ones the setting asks for, which has none at nought.
    pub fn of(&self, which: usize) -> Option<&FirstEchoes> {
        self.0.get(which.checked_sub(1)?)?.as_ref()
    }
}

/// What a preset has beside the settings: the echoes it plays.
pub const CARRIES: Carries = Carries {
    // The mark goes with it, or a preset could not be read back.
    takes: |name, parts| {
        let played = parts.get(PLAYED);
        played.is_some_and(|played| name == PLAYED || name.as_bytes() == played)
    },
    words: |parts| {
        let name = |at| {
            Some(
                words_of(parts.get(&part(at))?)?["name"]
                    .as_str()?
                    .to_string(),
            )
        };
        (0..ROOMS).filter_map(name).collect::<Vec<_>>().join(", ")
    },
};

// Every recording kept, as its part has it, and what was read of it.
type Kept = [Option<Arc<(Vec<u8>, Value)>>; ROOMS];

fn kept_in(parts: &Parts) -> Kept {
    std::array::from_fn(|at| {
        let bytes = parts.get(&part(at))?;
        Some(Arc::new((bytes.to_vec(), words_of(bytes)?)))
    })
}

// The same for the same recordings in the same places, for the page to
// have them back by: a step to undo, and A and B, are kept there.
fn mark(kept: &Kept) -> String {
    let mut sum = DefaultHasher::new();
    let bytes = kept
        .each_ref()
        .map(|kept| kept.as_ref().map(|kept| &kept.0));
    bytes.hash(&mut sum);
    format!("{:016x}", sum.finish())
}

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
    kept: Kept,
    // The one the page draws, and the last to have been read.
    at: Option<usize>,
    last: Option<usize>,
    // As they have stood while this is open, by their marks, the latest
    // last.
    stood: Vec<(String, Kept)>,
    // A room nothing is ever played through, for its times: made when a
    // page first asks for them.
    silent: Option<Box<Reverb>>,
}

// The one the settings play, if any.
fn used(hand: &Hand) -> Option<usize> {
    let which = KitRoom::PARAMS[ECHOES].plain(*hand.settings().get(ECHOES)?);
    (which.round() as usize).checked_sub(1)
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
            "stands": mark(&self.kept),
            "at": self.at.filter(|at| self.kept[*at].is_some()),
            "rooms": self.kept.each_ref().map(|kept| kept.as_ref().map(|kept| &kept.1)),
        }});
        hand.say(&told.to_string());
    }

    // Where the next goes: a place with nothing in it, or else the one
    // after the last, and never the one that is played.
    fn place(&self, hand: &Hand) -> usize {
        let used = used(hand);
        let from = self.last.map_or(0, |last| last + 1);
        let order = || (0..ROOMS).map(|k| (from + k) % ROOMS);
        order()
            .find(|at| self.kept[*at].is_none())
            .or_else(|| order().find(|at| Some(*at) != used))
            .unwrap_or(0)
    }

    fn put(&mut self, kept: Kept, hand: &Hand) {
        for (at, kept) in kept.iter().enumerate() {
            let was = hand.keep().get(&part(at));
            match kept {
                Some(kept) if was.as_ref() != Some(&kept.0) => {
                    hand.keep().put(&part(at), &kept.0);
                }
                None if was.is_some() => hand.keep().remove(&part(at)),
                _ => {}
            }
        }
        self.know(&self.kept.clone());
        self.know(&kept);
        self.kept = kept;
    }

    fn know(&mut self, kept: &Kept) {
        let mark = mark(kept);
        self.stood.retain(|(was, _)| *was != mark);
        self.stood.push((mark, kept.clone()));
        if self.stood.len() > STOOD {
            self.stood.remove(0);
        }
    }
}

impl Listener {
    // The seconds the room takes to fall 60 dB across the picture. One
    // that has heard nothing is what it is set to at once, so this is the
    // room that plays, but for a rate under 48 kHz, whose filters part
    // from these over 10 kHz alone.
    // `settings` come with the asking, since a host may not have passed on
    // one that has just been moved.
    fn line(&mut self, settings: &[f64]) -> Vec<f64> {
        let set = room_of(|index| KitRoom::PARAMS[index].plain(settings[index]) as f32);
        let room = self
            .silent
            .get_or_insert_with(|| Box::new(Reverb::new(RATE)));
        room.set(&Room {
            size: set.size,
            decay: set.decay,
            style: set.style,
            ..Room::default()
        });
        let (first, last) = ACROSS;
        let at = |k| first * (last / first).powf(k as f32 / (LINE - 1) as f32);
        let secs = (0..LINE).map(|k| f64::from(room.time_at(at(k))));
        secs.map(|secs| (secs * 1000.0).round() / 1000.0).collect()
    }
}

impl Side for Listener {
    fn hear(&mut self, message: &str, hand: &Hand) {
        let Ok(mut told) = serde_json::from_str::<Value>(message) else {
            return;
        };
        if let Some(of) = told["line"].as_u64() {
            let told = told["settings"].as_array().into_iter().flatten();
            let settings: Vec<f64> = told.filter_map(Value::as_f64).collect();
            if settings.len() == KitRoom::PARAMS.len() {
                let secs = self.line(&settings);
                hand.say(&json!({"line": {"of": of, "secs": secs}}).to_string());
            }
            return;
        }
        let Some(said) = told.get_mut("capture").map(Value::take) else {
            return;
        };
        let mut trouble = None;
        if said["take"].is_object() {
            trouble = self.take(&said["take"]).err();
        } else if said["drop"] == true {
            self.stop();
            self.at = None;
        } else if let Some(was) = said["lay"].as_str() {
            let stood = self.stood.iter().find(|(mark, _)| mark == was);
            if let Some((_, kept)) = stood.cloned() {
                self.put(kept, hand);
            }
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
                let at = self.place(hand);
                let now = told(&reading.name, &like);
                let mut kept = self.kept.clone();
                kept[at] = Some(Arc::new((written(&now, &like.echoed.echoes), now)));
                self.put(kept, hand);
                (self.at, self.last) = (Some(at), Some(at));
                self.say(hand, true, None);
            }
            Err(why) => self.say(hand, false, Some(words(why))),
        }
    }

    fn opened(&mut self, hand: &Hand) {
        self.kept = kept_in(&hand.keep().parts());
        self.know(&self.kept.clone());
        self.at = used(hand).filter(|at| *at < ROOMS && self.kept[*at].is_some());
        self.last = self.at;
        self.say(hand, false, None);
    }

    fn given(&mut self, parts: &Parts, hand: &Hand) {
        // Beside those that are here: A may play one while this is B's.
        let mut after = self.kept.clone();
        for (at, given) in after.iter_mut().zip(kept_in(parts)) {
            *at = given.or(at.take());
        }
        self.know(&after);
        let (before, after) = (mark(&self.kept), mark(&after));
        let told = json!({"capture": {"given": {"before": before, "after": after}}});
        hand.say(&told.to_string());
    }

    fn saving(&mut self, hand: &Hand) {
        let played = used(hand)
            .map(part)
            .filter(|name| hand.keep().get(name).is_some());
        if hand.keep().get(PLAYED) != played.as_ref().map(|name| name.clone().into_bytes()) {
            match played {
                Some(name) => {
                    hand.keep().put(PLAYED, name.as_bytes());
                }
                None => hand.keep().remove(PLAYED),
            }
        }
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

// How loud the echoes are, in every thousandth of a second of them:
// decibels under the loudest, for the page to draw.
const QUIETEST: f64 = -60.0;
fn heard(echoes: &FirstEchoes) -> Vec<i32> {
    let step = (ECHOES_RATE / 1000.0) as usize;
    let [left, right] = echoes.sides();
    let power: Vec<f64> = left
        .chunks(step)
        .zip(right.chunks(step))
        .map(|(l, r)| l.iter().chain(r).map(|x| f64::from(*x).powi(2)).sum())
        .collect();
    let loudest = power.iter().fold(1e-30, |most: f64, x| most.max(*x));
    let under = |x: &f64| (10.0 * (x / loudest).max(1e-30).log10()).max(QUIETEST);
    power.iter().map(|x| under(x).round() as i32).collect()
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
    let style = Style::ALL.iter().position(|one| *one == like.room.style);
    let points = |decay: &Decay| -> Vec<[f64; 2]> {
        let points = decay.points().iter();
        points.map(|p| [to(p.hz, 0), to(p.secs, 2)]).collect()
    };
    json!({
        "name": name,
        "size": to(100.0 * like.room.size, 0),
        "distance": to(100.0 * like.room.distance, 0),
        "predelay": to(like.predelay_ms, 0),
        "style": style.unwrap_or(0),
        "shape": shape,
        "walls": to(gain_to_db(like.room.walls), 1).clamp(lo, hi),
        "points": points(&like.room.decay),
        "breadth": [
            to(100.0 * like.room.wide, 0),
            to(100.0 * like.room.lows, 0),
            to(like.room.lows_under, 0),
        ],
        "echoed": {
            "size": to(100.0 * like.echoed.room.size, 0),
            "points": points(&like.echoed.room.decay),
            "out": to(like.echoed.out, 3),
            "heard": heard(&like.echoed.echoes),
        },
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
