//! The side a sound comes to, off the audio thread: what the page says
//! of it, and what the page is told.
//!
//! The page holds a name and an id and never the sound: undo, A and B
//! and a preset go back to one by its id, and this knows every sound
//! that has been in the instance since it was made. One that was taken
//! in is taken apart on a thread of its own, since that can take two
//! seconds and `hear` is on the thread that draws every window the
//! host has.
//!
//! What is played and kept is a second and a half at most. The file it
//! is a part of is held beside it while the instance is there, so that
//! another part can be taken, by a window opened again as well, and is
//! never written to a project. Where it was is written down on this
//! computer (`places`), by which a project opened again finds it, and
//! the others in its folder are a press away.

use crate::places::{Place, Places, beside, called};
use crate::sound::{shape, tallest};
use crate::{LONGEST_S, PART, RATE, STARTERS, Sound, Starter, starter};
use kit::{Ask, Hand, Parts, Side};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, channel};
use std::time::Duration;

/// How many it remembers: past this the one put away longest ago goes.
const KNOWN: usize = 32;
/// How many heights the page is given to draw it by, and a whole file
/// by, which is looked at closer.
const SHAPE: usize = 160;
const FILE_SHAPE: usize = 960;
/// The most of a file that is held, in seconds, and how many files.
pub const FILE_S: f64 = 60.0;
const FILES: usize = 4;
/// How many files the page may be reading at once.
const CAME: usize = 8;
/// The least of one that is played, in seconds.
pub const LEAST_S: f64 = 0.05;
/// How loud a file is where it starts, against its loudest.
const STARTS: f32 = 0.05;
/// How long a save waits for a sound still being taken apart, which is
/// far longer than one takes.
const WAITS: Duration = Duration::from_secs(10);

// A file as it was brought in, in one channel at `RATE`.
struct File {
    name: String,
    samples: Vec<f32>,
    shape: Vec<f32>,
    // Where it is, if that is known, and every sound in its folder as
    // it was read, itself among them.
    at: Option<PathBuf>,
    beside: Vec<PathBuf>,
}

impl File {
    fn of(name: String, at: Option<PathBuf>, bytes: &[u8]) -> Self {
        let one = |b: &[u8; 2]| f32::from(i16::from_le_bytes(*b)) / 32_768.0;
        let samples: Vec<f32> = bytes.as_chunks().0.iter().map(one).collect();
        let shape = shape(&samples, FILE_SHAPE);
        Self {
            name,
            samples,
            shape,
            beside: at.as_deref().map_or_else(Vec::new, beside),
            at,
        }
    }

    fn seconds(&self) -> f64 {
        self.samples.len() as f64 / RATE
    }

    // Where it starts, in seconds, a little ahead of the first of it.
    fn starts(&self) -> f64 {
        let peak = tallest(&self.samples);
        let first = self.samples.iter().position(|x| x.abs() > STARTS * peak);
        (first.unwrap_or(0) as f64 / RATE - 0.002).max(0.0)
    }

    // The part nearest to what was asked for that is in it.
    fn part(&self, from: f64, long: f64) -> Span {
        let seconds = self.seconds();
        let long = long.clamp(LEAST_S, LONGEST_S).min(seconds);
        let from = from.min(seconds - long).max(0.0);
        Span { from, long }
    }

    fn sound(&self, at: Span) -> Result<Sound, &'static str> {
        let (whole, from, long) = self.counted(at);
        Sound::part_of(&self.name, &whole, from, long)
    }

    // Whether `sound` is what this makes of `at`.
    fn has(&self, sound: &Sound, at: Span) -> bool {
        let (whole, from, long) = self.counted(at);
        sound.is_part_of(&whole, from, long)
    }

    fn counted(&self, at: Span) -> (Vec<f64>, usize, usize) {
        let whole = self.samples.iter().map(|x| f64::from(*x)).collect();
        let count = |seconds: f64| (seconds * RATE).round() as usize;
        (whole, count(at.from), count(at.long))
    }

    // How it goes over `at`, for one looking closer: no closer than a
    // height a sample.
    fn look(&self, at: Span) -> Vec<f32> {
        let end = |seconds: f64| ((seconds * RATE) as usize).min(self.samples.len());
        let part = &self.samples[end(at.from)..end(at.from + at.long)];
        shape(part, FILE_SHAPE.min(part.len()).max(1))
    }
}

// Which part of a file, in seconds.
#[derive(Clone, Copy, PartialEq)]
struct Span {
    from: f64,
    long: f64,
}

type Of = Option<(Arc<File>, Span)>;
type Made = Result<(Sound, Of), &'static str>;

// A sound that has been in the instance, and what it was cut from.
struct Known {
    id: String,
    sound: Arc<Sound>,
    of: Of,
}

// What a person did to bring one in, which is a step to undo: let go of
// a file, or took another part of one. `Back` is the file of what is
// played already, read again to be drawn, which is nobody's doing.
#[derive(Clone, Copy, PartialEq)]
enum Took {
    Nothing,
    AFile,
    APart,
    Back,
}

// One being taken apart: what it will go by, and what a person did.
struct Coming {
    id: Option<String>,
    took: Took,
    made: Receiver<Made>,
}

/// The side of a plugin that takes a sound in.
#[derive(Default)]
pub struct Sounds {
    known: Vec<Known>,
    now: Option<String>,
    coming: Option<Coming>,
    places: Places,
    // Where the last few files are that the page may be about to say it
    // has read, the newest last: a person steps through a folder faster
    // than some are read.
    came: Vec<PathBuf>,
    // Where the file of what is played was, for one that is not held,
    // and whether that is being read again.
    was: Option<Place>,
    again: bool,
}

impl Sounds {
    pub fn new() -> Self {
        Self::default()
    }

    /// One that keeps where files were in `list`, for a test.
    pub fn listing_in(list: PathBuf) -> Self {
        Self {
            places: Places::at(list),
            ..Self::default()
        }
    }

    fn knows(&self, id: &str) -> Option<&Known> {
        self.known.iter().find(|known| known.id == id)
    }

    fn playing(&self) -> Option<&Known> {
        self.knows(self.now.as_deref()?)
    }

    // Looks up where the file is of what is played, if it is not held.
    fn look_up(&mut self) {
        self.again = false;
        let lost = self.playing().filter(|known| known.of.is_none());
        self.was = lost.and_then(|known| self.places.find(&known.id));
    }

    // The newest last, so the one that goes is the one longest out. One
    // that is met again has the file it had.
    fn learn(&mut self, id: String, sound: Sound, of: Of) {
        let had = self.known.iter().position(|known| known.id == id);
        let had = had.map(|at| self.known.remove(at));
        let of = of.or_else(|| had.and_then(|known| known.of));
        if let Some((file, at)) = &of
            && let Some(place) = file.at.clone()
        {
            let (from, long) = (at.from, at.long);
            let file = place;
            self.places.keep(&id, &Place { file, from, long });
        }
        let sound = Arc::new(sound);
        self.known.push(Known { id, sound, of });
        if self.known.len() > KNOWN {
            let old = (self.known.iter()).position(|known| Some(&known.id) != self.now.as_ref());
            self.known.remove(old.unwrap_or(0));
        }
        // Of files, which are far larger, only the newest few.
        let mut held: Vec<Arc<File>> = Vec::new();
        for known in self.known.iter_mut().rev() {
            let Some((file, _)) = &known.of else { continue };
            if held.iter().any(|has| Arc::ptr_eq(has, file)) {
                continue;
            }
            match held.len() < FILES {
                true => held.push(file.clone()),
                false => known.of = None,
            }
        }
    }

    fn start(
        &mut self,
        id: Option<String>,
        took: Took,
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
            Some(known) => {
                let bytes = known.sound.written();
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
        self.look_up();
    }

    fn come(&mut self, made: Made, hand: &Hand) {
        let Some(Coming { id, took, .. }) = self.coming.take() else {
            return;
        };
        let (sound, of) = match made {
            Ok(made) => made,
            // The file is another now, or cannot be read: the sound is
            // as it was, with no file, and nobody asked.
            Err(_) if took == Took::Back => {
                self.was = None;
                return self.say(hand, json!({}));
            }
            Err(why) => return self.say(hand, json!({ "trouble": why })),
        };
        let id = id.unwrap_or_else(|| sound.id());
        self.learn(id.clone(), sound, of);
        self.play(Some(id), hand);
        let steps = matches!(took, Took::AFile | Took::APart);
        let mut more = json!({ "took": steps });
        if took == Took::APart {
            more["part"] = json!(true);
        }
        self.say(hand, more);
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
        self.start(id, Took::Nothing, || Ok((one.sound(), None)));
        self.say(hand, json!({}));
    }

    fn take(&mut self, asked: &Value, hand: &Hand) {
        const UNREAD: &str = "It could not be read";
        let name = asked["name"].as_str().unwrap_or_default().to_string();
        // Only a file that was said to have come, by its name: one a
        // webview could not place has none.
        let is_it = |at: &&PathBuf| !name.is_empty() && called(at).starts_with(&name);
        let at = self.came.iter().rev().find(is_it).cloned();
        let again = asked["again"] == true && std::mem::take(&mut self.again);
        let back = self.playing().zip(self.was.clone()).filter(|(_, was)| {
            let is_it = at.as_deref() == Some(&*was.file);
            again && is_it
        });
        let back = back.map(|(known, was)| (known.id.clone(), known.sound.clone(), was));
        let most = 2 * (FILE_S * RATE) as usize + 2;
        // A minute of it is some millions of letters, which are read on
        // the thread that takes it apart.
        let Some(data) = asked["data"].as_str().map(String::from) else {
            return self.say(hand, json!({ "trouble": UNREAD }));
        };
        let read = move || {
            let bytes = kit_probe::pictures::unpacked(&data).filter(|bytes| bytes.len() <= most);
            Ok(File::of(name, at, &bytes.ok_or(UNREAD)?))
        };
        if let Some((id, sound, was)) = back {
            self.start(Some(id), Took::Back, move || {
                let file = read()?;
                let part = Span {
                    from: was.from,
                    long: was.long,
                };
                match file.has(&sound, part) {
                    true => Ok((Sound::clone(&sound), Some((Arc::new(file), part)))),
                    false => Err(UNREAD),
                }
            });
            return;
        }
        self.start(None, Took::AFile, move || {
            let file = read()?;
            let at = file.starts();
            let part = file.part(at, LONGEST_S.min(file.seconds() - at));
            Ok((file.sound(part)?, Some((Arc::new(file), part))))
        });
        self.say(hand, json!({}));
    }

    // Another part of the file that what is played was cut from.
    fn part(&mut self, asked: &Value, hand: &Hand) {
        let Some((file, _)) = self.playing().and_then(|known| known.of.clone()) else {
            let why = "Choose the file again to take another part of it";
            return self.say(hand, json!({ "trouble": why }));
        };
        let number = |key: &str| asked[key].as_f64().unwrap_or(0.0);
        let part = file.part(number("from"), number("long"));
        self.start(None, Took::APart, move || {
            Ok((file.sound(part)?, Some((file, part))))
        });
        self.say(hand, json!({}));
    }

    // Has the page read `file`, as one let go of is.
    fn give(&mut self, file: PathBuf, hand: &Hand) {
        self.expect(file.clone());
        hand.ask(Ask::Give(file));
    }

    fn expect(&mut self, file: PathBuf) {
        self.came.retain(|had| *had != file);
        self.came.push(file);
        self.came.drain(..self.came.len().saturating_sub(CAME));
    }

    // The one that is `at` in the folder of this, from 1.
    fn step(&mut self, at: u64, hand: &Hand) {
        let held = self.playing().and_then(|known| known.of.as_ref());
        let at = usize::try_from(at).ok().and_then(|at| at.checked_sub(1));
        let next = held.zip(at).and_then(|((file, _), at)| file.beside.get(at));
        if let Some(next) = next.cloned() {
            self.again = false;
            self.give(next, hand);
        }
    }

    // Has the file of what is played read again, to be drawn.
    fn bring_back(&mut self, hand: &Hand) {
        let Some(was) = &self.was else { return };
        let file = was.file.clone();
        self.again = true;
        self.give(file, hand);
    }

    // Part of the file as it goes, for one looking closer at it.
    fn look(&self, asked: &Value, hand: &Hand) {
        let held = self.playing().and_then(|known| known.of.as_ref());
        let Some((file, _)) = held else { return };
        let number = |key: &str| asked[key].as_f64().unwrap_or(0.0);
        let long = number("long").clamp(LEAST_S, FILE_S).min(file.seconds());
        let from = number("from").min(file.seconds() - long).max(0.0);
        let look = json!({
            "from": short(from),
            "long": short(long),
            "shape": file.look(Span { from, long }).iter().map(tall).collect::<Vec<_>>(),
        });
        hand.say(&json!({ "sound": { "look": look } }).to_string());
    }

    // What the page is told: the sound there is now, whether one is
    // coming, those the kit brings, and `more` of what has happened.
    fn say(&self, hand: &Hand, more: Value) {
        let now = self.playing().map(|known| {
            let mut now = card(&known.id, &known.sound);
            now["file"] = json!(known.of.as_ref().map(shown));
            now["was"] = json!(self.was.is_some());
            now
        });
        let coming = self.coming.as_ref();
        let mut said = json!({
            "now": now,
            "busy": coming.is_some_and(|coming| coming.took != Took::Back),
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

fn tall(x: &f32) -> Value {
    json!((f64::from(*x) * 100.0).round() / 100.0)
}

// A file and the part of it that is played, as a page draws them, and
// where it stands among those in its folder, with the names of the two
// on either side of it.
fn shown((file, at): &(Arc<File>, Span)) -> Value {
    let here = file.at.as_ref();
    let here = here.and_then(|at| file.beside.iter().position(|one| one == at));
    let name = |at: Option<usize>| at.and_then(|at| file.beside.get(at)).map(|one| called(one));
    let beside = here.map(|at| {
        json!({
            "at": at + 1,
            "many": file.beside.len(),
            "last": name(at.checked_sub(1)),
            "next": name(Some(at + 1)),
        })
    });
    json!({
        "beside": beside,
        "seconds": short(file.seconds()),
        "from": short(at.from),
        "long": short(at.long),
        "shape": file.shape.iter().map(tall).collect::<Vec<_>>(),
    })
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
        if let Some(part) = asked.get("part") {
            return self.part(part, hand);
        }
        if let Some(at) = asked.get("step").and_then(Value::as_u64) {
            return self.step(at, hand);
        }
        if let Some(at) = asked.get("look") {
            return self.look(at, hand);
        }
        if asked.contains_key("again") {
            return self.bring_back(hand);
        }
        match asked.get("use") {
            Some(id) => self.asked(id.as_str().map(String::from), hand),
            None => self.say(hand, json!({})),
        }
    }

    fn came(&mut self, file: &Path, _hand: &Hand) {
        self.expect(file.to_path_buf());
        self.again = false;
    }

    // One that has gone from the folder is said to have.
    fn answered(&mut self, ask: &Ask, went: Result<(), String>, hand: &Hand) {
        let (Ask::Give(file), Err(why)) = (ask, went) else {
            return;
        };
        if self.came.last() != Some(file) {
            return;
        }
        self.came.pop();
        if std::mem::take(&mut self.again) {
            self.was = None;
            return self.say(hand, json!({}));
        }
        self.say(hand, json!({ "trouble": why }));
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
            self.learn(id, sound, None);
        }
        self.came.clear();
        self.look_up();
        self.say(hand, json!({}));
    }

    fn saving(&mut self, hand: &Hand) {
        // A file only to be drawn is no part of what is saved.
        let Some(coming) = self.coming.as_ref().filter(|one| one.took != Took::Back) else {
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
            self.learn(id, sound, None);
            said
        });
        self.say(hand, json!({ "given": given }));
    }
}
