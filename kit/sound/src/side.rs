//! The side a sound comes to, off the audio thread: what the page says
//! of it, and what the page is told.
//!
//! The page holds a name and an id and never the sound: undo, A and B
//! and a preset go back to one by its id, and this knows every sound
//! that has been in the instance since it was made. One that was taken
//! in is taken apart on a thread of its own, since that can take two
//! seconds and `hear` is on the thread that draws every window the
//! host has.

use crate::{LONGEST_S, PART, RATE, STARTERS, Sound, Starter, starter};
use kit::{Hand, Parts, Side};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, channel};
use std::time::Duration;

/// How many it remembers: past this the one put away longest ago goes.
const KNOWN: usize = 32;
/// How many heights the page is given to draw it by.
const SHAPE: usize = 160;
/// How long a save waits for a sound still being taken apart, which is
/// far longer than one takes.
const WAITS: Duration = Duration::from_secs(10);

type Made = Result<Sound, &'static str>;

// One being taken apart: what it will go by, and whether a person has
// just brought it in, which is a step to undo.
struct Coming {
    id: Option<String>,
    took: bool,
    made: Receiver<Made>,
}

/// The side of a plugin that takes a sound in.
#[derive(Default)]
pub struct Sounds {
    known: Vec<(String, Arc<Sound>)>,
    now: Option<String>,
    coming: Option<Coming>,
}

impl Sounds {
    pub fn new() -> Self {
        Self::default()
    }

    fn knows(&self, id: &str) -> Option<&Arc<Sound>> {
        let known = self.known.iter().find(|(has, _)| has == id);
        known.map(|(_, sound)| sound)
    }

    // The newest last, so the one that goes is the one longest out.
    fn learn(&mut self, id: String, sound: Sound) {
        self.known.retain(|(has, _)| *has != id);
        self.known.push((id, Arc::new(sound)));
        if self.known.len() > KNOWN {
            let old = self
                .known
                .iter()
                .position(|(id, _)| Some(id) != self.now.as_ref());
            self.known.remove(old.unwrap_or(0));
        }
    }

    fn start(
        &mut self,
        id: Option<String>,
        took: bool,
        make: impl FnOnce() -> Made + Send + 'static,
    ) {
        let (give, made) = channel();
        // One still coming is not waited for: the last asked for is
        // the one that is wanted.
        self.coming = Some(Coming { id, took, made });
        std::thread::spawn(move || drop(give.send(make())));
    }

    // Plays the one that goes by `id` from now on, or none.
    fn play(&mut self, id: Option<String>, hand: &Hand) {
        match id.as_deref().and_then(|id| self.knows(id)) {
            Some(sound) => {
                let bytes = sound.written();
                if hand.keep().get(PART).as_deref() != Some(&bytes) {
                    hand.keep().put(PART, &bytes);
                }
                self.now = id;
            }
            None => {
                if hand.keep().get(PART).is_some() {
                    hand.keep().remove(PART);
                }
                self.now = None;
            }
        }
    }

    fn come(&mut self, made: Made, hand: &Hand) {
        let Some(Coming { id, took, .. }) = self.coming.take() else {
            return;
        };
        let sound = match made {
            Ok(sound) => sound,
            Err(why) => return self.say(hand, json!({ "trouble": why })),
        };
        let id = id.unwrap_or_else(|| sound.id());
        self.learn(id.clone(), sound);
        self.play(Some(id), hand);
        self.say(hand, json!({ "took": took }));
    }

    // One that a person's page asked for by its id.
    fn asked(&mut self, id: Option<String>, hand: &Hand) {
        self.coming = None;
        let known = id.as_deref().is_none_or(|id| self.knows(id).is_some());
        if known {
            self.play(id, hand);
            return self.say(hand, json!({}));
        }
        let Some(one) = id.as_deref().and_then(starter) else {
            return self.say(hand, json!({ "trouble": "That sound is no longer here" }));
        };
        self.start(id, false, || Ok(one.sound()));
        self.say(hand, json!({}));
    }

    fn take(&mut self, asked: &Value, hand: &Hand) {
        let name = asked["name"].as_str().unwrap_or_default().to_string();
        let samples = asked["data"]
            .as_str()
            .and_then(kit_probe::pictures::unpacked)
            .filter(|bytes| bytes.len() <= 2 * (LONGEST_S * RATE) as usize + 2);
        let Some(bytes) = samples else {
            return self.say(hand, json!({ "trouble": "It could not be read" }));
        };
        self.start(None, true, move || {
            let one = |b: &[u8; 2]| f64::from(i16::from_le_bytes(*b)) / 32_768.0;
            let samples: Vec<f64> = bytes.as_chunks().0.iter().map(one).collect();
            Sound::new(&name, &samples)
        });
        self.say(hand, json!({}));
    }

    // What the page is told: the sound there is now, whether one is
    // coming, those the kit brings, and `more` of what has happened.
    fn say(&self, hand: &Hand, more: Value) {
        let now = self.now.as_ref().and_then(|id| Some((id, self.knows(id)?)));
        let mut said = json!({
            "now": now.map(|(id, sound)| card(id, sound)),
            "busy": self.coming.is_some(),
            "starters": starters(),
        });
        if let (Some(said), Some(more)) = (said.as_object_mut(), more.as_object()) {
            said.extend(more.clone());
        }
        hand.say(&json!({ "sound": said }).to_string());
    }
}

/// The kit's own, as a page lists them.
pub fn starters() -> Vec<Value> {
    let one = |one: &Starter| json!({ "id": one.key, "name": one.name });
    STARTERS.iter().map(one).collect()
}

// Numbers for a picture, to three figures: a page has no use for more
// and they are sent at every change.
fn short(x: f64) -> Value {
    json!((x * 1000.0).round() / 1000.0)
}

/// What a page is told of a sound, for `card()` in `sound.js`.
pub fn card(id: &str, sound: &Sound) -> Value {
    let body = &sound.body;
    let mode = |m: &kit_dsp::Mode| json!([short(m.ratio), short(m.gain), short(m.ring)]);
    json!({
        "id": id,
        "name": sound.name,
        "seconds": short(sound.long() / RATE),
        "pitched": body.pitched,
        "root": short(body.root_hz),
        "ring": short(body.ring_s),
        "explained": short(body.explained),
        "modes": body.modes.iter().map(mode).collect::<Vec<_>>(),
        "shape": sound.shape(SHAPE).iter().map(|x| short(f64::from(*x))).collect::<Vec<_>>(),
    })
}

impl Side for Sounds {
    fn hear(&mut self, message: &str, hand: &Hand) {
        let Ok(said) = serde_json::from_str::<Value>(message) else {
            return;
        };
        let Some(asked) = said.get("sound").and_then(Value::as_object) else {
            return;
        };
        if let Some(sound) = asked.get("take") {
            return self.take(sound, hand);
        }
        match asked.get("use") {
            Some(id) => self.asked(id.as_str().map(String::from), hand),
            None => self.say(hand, json!({})),
        }
    }

    fn tick(&mut self, hand: &Hand) {
        let Some(coming) = &self.coming else {
            return;
        };
        match coming.made.try_recv() {
            Ok(made) => self.come(made, hand),
            Err(TryRecvError::Empty) => (),
            Err(TryRecvError::Disconnected) => self.come(Err("It could not be read"), hand),
        }
    }

    fn opened(&mut self, hand: &Hand) {
        // What was on its way belonged to the project before.
        self.coming = None;
        self.now = None;
        if let Some(sound) = Sound::kept(&hand.keep().parts()) {
            let id = sound.id();
            self.now = Some(id.clone());
            self.learn(id, sound);
        }
        self.say(hand, json!({}));
    }

    fn saving(&mut self, hand: &Hand) {
        let Some(coming) = &self.coming else {
            return;
        };
        match coming.made.recv_timeout(WAITS) {
            Ok(made) => self.come(made, hand),
            Err(RecvTimeoutError::Timeout) => (),
            Err(RecvTimeoutError::Disconnected) => self.come(Err("It could not be read"), hand),
        }
    }

    // The page puts it, with the preset's settings, as one step.
    fn given(&mut self, parts: &Parts, hand: &Hand) {
        let given = Sound::kept(parts).map(|sound| {
            let id = sound.id();
            let said = json!({ "id": id, "name": sound.name });
            self.learn(id, sound);
            said
        });
        self.say(hand, json!({ "given": given }));
    }
}
