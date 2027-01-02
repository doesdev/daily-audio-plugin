//! A chain as a person lays it out, and as a project keeps it: words
//! in the form every chain of ours is written in
//! (`kit_probe::chain`), with what only Kit Chain needs beside them.
//! What each plugin in it saves is kept apart, under the step's own
//! number, and never looked into.

use crate::outs::{LEVELS, MOST_OUTS, Out};
use crate::parts::Kind;
use crate::plan::{Gives, LANES, Place, SPLITS, STEPS};
use crate::worn::Wear;
use kit_dsp::{BandMix, MOST_BANDS};
use kit_hold::Format;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// How many settings the chain has for a host to move what is inside.
pub const HANDS: usize = 16;
/// The most settings one of them moves.
pub const GRIPS: usize = 32;
const LONGEST: usize = 200;

/// Which plugin: the name of its file and the format it is in, which is
/// how it is found on another machine, and what it goes by inside.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Which {
    pub file: String,
    pub format: Format,
    pub id: String,
    pub name: String,
    pub maker: String,
    pub version: String,
}

/// What a step's sidechain hears.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Hears {
    /// The chain's own sidechain.
    #[default]
    Track,
    /// What comes into the chain.
    In,
    /// What comes out of this step, which is before it.
    After(u32),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Step {
    /// Its number for as long as the chain lives, never used again.
    pub key: u32,
    pub which: Which,
    pub wear: Wear,
    pub hears: Hears,
    /// What those after it hear of the notes it plays, or `None` for as
    /// it is with a plugin of its kind.
    pub gives: Option<Gives>,
    /// How each of its outputs is heard, or `None` for its first alone.
    /// One past the end is as it comes.
    pub outs: Option<Vec<Out>>,
    /// Whether it is never to be copied, not even to move it.
    pub alone: bool,
}

/// How the sound is parted for a split's lanes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Parted {
    Alike,
    By(Kind),
    /// By which lane each output before it is for (`Out::lane`).
    Outs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Split {
    pub key: u32,
    pub parted: Parted,
    pub lanes: Vec<Vec<Step>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Step(Step),
    Split(Split),
}

/// One setting of one step, moved by a Hand from `from` to `to`, in
/// the setting's own units. `to` may be the lower.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    pub hand: usize,
    pub step: u32,
    pub id: u32,
    pub from: f64,
    pub to: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layout {
    pub items: Vec<Item>,
    pub grips: Vec<Grip>,
    /// The step that is heard with nothing after it.
    pub solo: Option<u32>,
    /// The last number given to anything in it.
    pub last: u32,
}

fn words(value: &Value, key: &str) -> String {
    let text = value.get(key).and_then(Value::as_str).unwrap_or("");
    text.chars().take(LONGEST).collect()
}

fn whole(value: &Value) -> u32 {
    value.as_u64().and_then(|n| n.try_into().ok()).unwrap_or(0)
}

fn within(value: &Value, lo: f32, hi: f32, or: f32) -> f32 {
    let at = value.as_f64().map(|x| x as f32).filter(|x| x.is_finite());
    at.map_or(or, |x| x.clamp(lo, hi))
}

fn numbers<const N: usize>(value: &Value, lo: f32, hi: f32, or: f32) -> [f32; N] {
    std::array::from_fn(|k| within(&value[k], lo, hi, or))
}

fn read_wear(value: &Value) -> Wear {
    let fresh = Wear::default();
    let mix = &value["mix"];
    Wear {
        on: value["on"].as_bool().unwrap_or(fresh.on),
        matched: value["match"].as_bool().unwrap_or(fresh.matched),
        trim: within(&value["trim"], -24.0, 24.0, fresh.trim),
        notes: value["notes"].as_bool().unwrap_or(fresh.notes),
        mix: BandMix {
            count: (whole(&mix["bands"]) as usize).clamp(1, MOST_BANDS),
            borders: numbers(&mix["at"], 0.0, 20_000.0, 1000.0),
            mixes: numbers(&mix["much"], 0.0, 1.0, 1.0),
            at_once: mix["now"].as_bool().unwrap_or(false),
        },
    }
}

/// What a step's id is under. A CLAP's is where it was before there was
/// another, so that a chain of CLAPs is written as it always was.
pub fn id_key(format: Format) -> &'static str {
    match format {
        Format::Clap => "clap",
        Format::Vst3 => "vst3",
    }
}

fn read_out(value: &Value) -> Out {
    let fresh = Out::default();
    let [lo, hi] = LEVELS;
    Out {
        level: within(&value["level"], lo, hi, fresh.level),
        on: value["on"].as_bool().unwrap_or(fresh.on),
        lane: (whole(&value["lane"]) as usize).min(LANES - 1),
    }
}

fn read_step(value: &Value) -> Option<Step> {
    let both = [Format::Clap, Format::Vst3];
    let ids = both.map(|format| (words(value, id_key(format)), format));
    let (id, format) = ids.into_iter().find(|(id, _)| !id.is_empty())?;
    let which = Which {
        file: words(value, "file"),
        format,
        id,
        // Ours are `plugin` in a chain, and anybody else's `name`.
        name: match words(value, "plugin") {
            name if name.is_empty() => words(value, "name"),
            name => name,
        },
        maker: words(value, "maker"),
        version: words(value, "version"),
    };
    // One a person described by hand is not one to be held.
    (!which.file.is_empty()).then(|| Step {
        key: whole(&value["key"]),
        which,
        wear: read_wear(value),
        hears: match (&value["hears"], whole(&value["hears"])) {
            (Value::String(word), _) if word == "in" => Hears::In,
            (_, 0) => Hears::Track,
            (_, step) => Hears::After(step),
        },
        gives: Gives::ALL
            .into_iter()
            .find(|gives| value["gives"] == gives.word()),
        outs: value["outs"].as_array().map(|all| {
            let all = all.iter().take(MOST_OUTS);
            all.map(read_out).collect()
        }),
        alone: value["alone"] == true,
    })
}

fn read_split(value: &Value) -> Option<Split> {
    let told = value["lanes"].as_array()?;
    let ends = numbers(&value["at"], 20.0, 20_000.0, 1000.0);
    let parted = match value["split"].as_str()? {
        "alike" => Parted::Alike,
        "pitch" => Parted::By(Kind::Pitch {
            bands: told.len().clamp(2, LANES),
            ends,
        }),
        "sides" => Parted::By(Kind::MidSide),
        "hits" => Parted::By(Kind::Hits),
        "outputs" => Parted::Outs,
        _ => return None,
    };
    let lanes = match parted {
        Parted::Alike | Parted::Outs => told.len().clamp(2, LANES),
        Parted::By(kind) => kind.lanes(),
    };
    let steps = |lane: usize| -> Vec<Step> {
        let steps = told.get(lane).and_then(|lane| lane["steps"].as_array());
        steps.into_iter().flatten().filter_map(read_step).collect()
    };
    Some(Split {
        key: whole(&value["key"]),
        parted,
        lanes: (0..lanes).map(steps).collect(),
    })
}

fn write_step(step: &Step) -> Value {
    let Step { which, wear, .. } = step;
    let ours = which.maker == kit::VENDOR;
    let mut words = json!({
        "kind": if ours { "ours" } else { "other" },
        if ours { "plugin" } else { "name" }: which.name,
        "file": which.file,
        id_key(which.format): which.id,
        "maker": which.maker,
        "version": which.version,
        "key": step.key,
        "on": wear.on,
        "match": wear.matched,
        "trim": wear.trim,
        "mix": {
            "bands": wear.mix.count,
            "at": wear.mix.borders,
            "much": wear.mix.mixes,
        },
        "hears": match step.hears {
            Hears::Track => json!(0),
            Hears::In => json!("in"),
            Hears::After(step) => json!(step),
        },
        "alone": step.alone,
    });
    // Said only where it is not as every step was before it could be
    // said, so that a chain with none is written as it always was.
    if wear.mix.at_once {
        words["mix"]["now"] = json!(true);
    }
    if !wear.notes {
        words["notes"] = json!(false);
    }
    if let Some(gives) = step.gives {
        words["gives"] = json!(gives.word());
    }
    if let Some(outs) = &step.outs {
        let one = |out: &Out| {
            let mut words = json!({ "level": out.level, "on": out.on });
            if out.lane > 0 {
                words["lane"] = json!(out.lane);
            }
            words
        };
        words["outs"] = outs.iter().map(one).collect();
    }
    words
}

fn write_split(split: &Split) -> Value {
    let (name, ends) = match split.parted {
        Parted::Alike => ("alike", Vec::new()),
        Parted::By(Kind::Pitch { bands, ends }) => ("pitch", ends[..bands - 1].to_vec()),
        Parted::By(Kind::MidSide) => ("sides", Vec::new()),
        Parted::By(Kind::Hits) => ("hits", Vec::new()),
        Parted::Outs => ("outputs", Vec::new()),
    };
    let lane = |steps: &Vec<Step>| {
        let steps: Vec<Value> = steps.iter().map(write_step).collect();
        json!({ "steps": steps })
    };
    let lanes: Vec<Value> = split.lanes.iter().map(lane).collect();
    json!({
        "kind": "split",
        "split": name,
        "at": ends,
        "key": split.key,
        "lanes": lanes,
    })
}

impl Item {
    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        let (one, lanes) = match self {
            Self::Step(step) => (Some(step), None),
            Self::Split(split) => (None, Some(&split.lanes)),
        };
        one.into_iter().chain(lanes.into_iter().flatten().flatten())
    }

    fn steps_mut(&mut self) -> impl Iterator<Item = &mut Step> {
        let (one, lanes) = match self {
            Self::Step(step) => (Some(step), None),
            Self::Split(split) => (None, Some(&mut split.lanes)),
        };
        one.into_iter().chain(lanes.into_iter().flatten().flatten())
    }
}

impl Layout {
    /// What is said, held to what a chain can be: no more steps than it
    /// has room for, each with a number of its own. One with none, or
    /// another's, is new and is given the next.
    pub fn read(value: &Value) -> Self {
        let told = value["steps"].as_array();
        let mut layout = Self {
            items: Vec::new(),
            grips: Vec::new(),
            solo: Some(whole(&value["solo"])).filter(|key| *key > 0),
            last: whole(&value["last"]),
        };
        let mut left = (STEPS, SPLITS);
        for one in told.into_iter().flatten() {
            let item = match one["kind"] == "split" {
                true => read_split(one).map(Item::Split),
                false => read_step(one).map(Item::Step),
            };
            let Some(mut item) = item else {
                continue;
            };
            if let Item::Split(split) = &mut item {
                if left.1 == 0 {
                    continue;
                }
                left.1 -= 1;
                for lane in &mut split.lanes {
                    lane.truncate(left.0);
                    left.0 -= lane.len();
                }
            } else if left.0 == 0 {
                continue;
            } else {
                left.0 -= 1;
            }
            layout.items.push(item);
        }
        layout.number();
        let has = |key: u32| layout.steps().any(|step| step.key == key);
        let grips = value["hands"].as_array().into_iter().flatten();
        let grips: Vec<Grip> = grips
            .map(|one| Grip {
                hand: whole(&one["hand"]) as usize,
                step: whole(&one["step"]),
                id: whole(&one["id"]),
                from: one["from"].as_f64().unwrap_or(0.0),
                to: one["to"].as_f64().unwrap_or(1.0),
            })
            .filter(|grip| grip.hand < HANDS && has(grip.step))
            .take(HANDS * GRIPS)
            .collect();
        layout.solo = layout.solo.filter(|key| has(*key));
        layout.grips = grips;
        layout
    }

    // The number of everything in it, in order.
    fn keys(&mut self) -> Vec<&mut u32> {
        let mut keys: Vec<&mut u32> = Vec::new();
        for item in &mut self.items {
            match item {
                Item::Step(step) => keys.push(&mut step.key),
                Item::Split(split) => {
                    keys.push(&mut split.key);
                    let steps = split.lanes.iter_mut().flatten();
                    keys.extend(steps.map(|step| &mut step.key));
                }
            }
        }
        keys
    }

    fn number(&mut self) {
        let mut seen = Vec::new();
        let mut last = self.last;
        let keys = self.keys();
        let most = keys.iter().map(|key| **key).max().unwrap_or(0);
        last = last.max(most);
        for key in keys {
            if *key == 0 || seen.contains(key) {
                last += 1;
                *key = last;
            }
            seen.push(*key);
        }
        self.last = last;
    }

    /// The same with everything in it numbered past `last`, for it to
    /// come into a chain that has had numbers up to that: each number
    /// that was, and what it is now. Nothing is soloed in it.
    pub fn numbered_past(&self, last: u32) -> (Self, BTreeMap<u32, u32>) {
        let mut layout = Self {
            last,
            solo: None,
            ..self.clone()
        };
        let mut now = BTreeMap::new();
        for key in layout.keys() {
            let next = last + 1 + now.len() as u32;
            now.insert(*key, next);
            *key = next;
        }
        layout.last = last + now.len() as u32;
        let steps = layout.items.iter_mut().flat_map(Item::steps_mut);
        for step in steps {
            if let Hears::After(key) = step.hears {
                // What is not there is heard as what comes in.
                step.hears = now.get(&key).map_or(Hears::In, |key| Hears::After(*key));
            }
        }
        for grip in &mut layout.grips {
            grip.step = now.get(&grip.step).copied().unwrap_or(0);
        }
        (layout, now)
    }

    pub fn parse(text: &str) -> Self {
        Self::read(&serde_json::from_str(text).unwrap_or(Value::Null))
    }

    pub fn write(&self) -> Value {
        let item = |item: &Item| match item {
            Item::Step(step) => write_step(step),
            Item::Split(split) => write_split(split),
        };
        let grip = |grip: &Grip| {
            json!({
                "hand": grip.hand,
                "step": grip.step,
                "id": grip.id,
                "from": grip.from,
                "to": grip.to,
            })
        };
        json!({
            "form": 1,
            "end": { "kind": "itself" },
            "steps": self.items.iter().map(item).collect::<Vec<_>>(),
            "hands": self.grips.iter().map(grip).collect::<Vec<_>>(),
            "solo": self.solo,
            "last": self.last,
        })
    }

    /// The same with the number `uid` says each step goes by now.
    pub fn write_with(&self, uid: impl Fn(u32) -> Option<u64>) -> Value {
        fn give(steps: &mut Value, uid: &impl Fn(u32) -> Option<u64>) {
            for step in steps.as_array_mut().into_iter().flatten() {
                if let Some(uid) = uid(whole(&step["key"])) {
                    step["uid"] = json!(uid.to_string());
                }
                let lanes = step.get_mut("lanes").and_then(Value::as_array_mut);
                for lane in lanes.into_iter().flatten() {
                    give(&mut lane["steps"], uid);
                }
            }
        }
        let mut words = self.write();
        give(&mut words["steps"], &uid);
        words
    }

    /// Every step, those of lanes one lane after another.
    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.items.iter().flat_map(Item::steps)
    }

    pub fn step(&self, key: u32) -> Option<&Step> {
        self.steps().find(|step| step.key == key)
    }

    /// The same with the step `key` at rest.
    pub fn resting(&self, key: u32) -> Self {
        let mut layout = self.clone();
        for item in &mut layout.items {
            let one = item.steps_mut().find(|step| step.key == key);
            one.into_iter().for_each(|step| step.wear.on = false);
        }
        layout
    }

    pub fn splits(&self) -> impl Iterator<Item = &Split> {
        self.items.iter().filter_map(|item| match item {
            Item::Split(split) => Some(split),
            Item::Step(_) => None,
        })
    }

    /// The same for a plan to be made of, `seat` being where whatever
    /// has a number sits. What sits nowhere is gone by: a step, and of
    /// a split all but its first lane, since with nothing to part the
    /// sound there is nothing to add back.
    pub fn places(&self, seat: impl Fn(u32) -> Option<usize>) -> Vec<Place> {
        let lane = |steps: &Vec<Step>| steps.iter().filter_map(|s| seat(s.key)).collect();
        let places = self.items.iter().flat_map(|item| match item {
            Item::Step(step) => seat(step.key).map(Place::Step).into_iter().collect(),
            Item::Split(split) => {
                let lanes: Vec<Vec<usize>> = split.lanes.iter().map(lane).collect();
                match (split.parted, seat(split.key)) {
                    (Parted::Alike, _) => vec![Place::Alike(lanes)],
                    (Parted::Outs, _) => vec![Place::Outs(lanes)],
                    (Parted::By(_), Some(seat)) => vec![Place::Parted(seat, lanes)],
                    (Parted::By(_), None) => lanes[0].iter().copied().map(Place::Step).collect(),
                }
            }
        });
        places.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // As a song has a step that was kept before there was any format
    // but the one.
    const OLDER: &str = r#"{"end":{"kind":"itself"},"form":1,"hands":[],"last":3,"solo":null,"steps":[{"alone":false,"clap":"com.somebody.one","file":"One","hears":0,"key":3,"kind":"other","maker":"Somebody","match":true,"mix":{"at":[1000.0,1000.0,1000.0,1000.0,1000.0],"bands":1,"much":[1.0,1.0,1.0,1.0,1.0,1.0]},"name":"One","on":true,"trim":0.0,"version":"1.0"}]}"#;

    #[test]
    fn a_chain_from_before_there_were_two_formats_is_read_and_written_as_it_was() {
        let layout = Layout::parse(OLDER);
        let step = layout.steps().next().expect("it has one");
        assert_eq!(step.which.format, Format::Clap);
        assert_eq!(layout.write().to_string(), OLDER);
    }

    #[test]
    fn a_step_that_is_told_no_notes_is_kept_so_and_any_other_is_as_it_was() {
        let mut layout = Layout::parse(OLDER);
        assert!(layout.steps().all(|step| step.wear.notes));
        let steps = layout.items.iter_mut().flat_map(Item::steps_mut);
        steps.for_each(|step| step.wear.notes = false);
        let again = Layout::read(&layout.write());
        assert_eq!(again, layout);
        assert!(again.steps().all(|step| !step.wear.notes));
    }

    #[test]
    fn a_mix_by_band_with_no_latency_is_kept_so_and_any_other_is_as_it_was() {
        let mut layout = Layout::parse(OLDER);
        assert!(layout.steps().all(|step| !step.wear.mix.at_once));
        let steps = layout.items.iter_mut().flat_map(Item::steps_mut);
        steps.for_each(|step| step.wear.mix.at_once = true);
        let again = Layout::read(&layout.write());
        assert_eq!(again, layout);
        assert!(again.steps().all(|step| step.wear.mix.at_once));
    }

    #[test]
    fn what_is_heard_of_a_plugin_is_kept_and_one_nobody_asked_of_is_as_it_was() {
        let mut layout = Layout::parse(OLDER);
        assert!(layout.steps().all(|step| step.outs.is_none()));
        let hears = [
            Vec::new(),
            vec![
                Out::default(),
                Out {
                    level: -7.5,
                    on: false,
                    lane: 0,
                },
                Out {
                    lane: 3,
                    ..Out::default()
                },
            ],
        ];
        for outs in hears {
            let steps = layout.items.iter_mut().flat_map(Item::steps_mut);
            steps.for_each(|step| step.outs = Some(outs.clone()));
            let again = Layout::read(&layout.write());
            assert_eq!(again, layout);
        }
        // What says nothing is as it comes, and what is past what there
        // may be is as near as there may be.
        let mut words = layout.write();
        words["steps"][0]["outs"] = json!([{}, { "level": 90 }]);
        let read = Layout::read(&words);
        let outs = read.steps().next().and_then(|step| step.outs.clone());
        let loud = Out {
            level: LEVELS[1],
            ..Out::default()
        };
        assert_eq!(outs, Some(vec![Out::default(), loud]));
        words["steps"][0]["outs"] = json!([{ "lane": 90 }]);
        let read = Layout::read(&words);
        let outs = read.steps().next().and_then(|step| step.outs.clone());
        assert_eq!(outs.map(|outs| outs[0].lane), Some(LANES - 1));
    }

    // A split of `lanes`, by pitch or not, as a song has it.
    fn split(how: &str, lanes: usize) -> Value {
        let at: Vec<f32> = (1..lanes).map(|k| k as f32 * 200.0).collect();
        json!({
            "form": 1, "last": 1, "solo": null, "hands": [], "end": { "kind": "itself" },
            "steps": [{
                "kind": "split", "key": 1, "split": how,
                "at": if how == "pitch" { at } else { Vec::new() },
                "lanes": vec![json!({ "steps": [] }); lanes],
            }],
        })
    }

    #[test]
    fn a_split_of_as_many_lanes_as_there_can_be_or_fewer_is_kept_as_it_was() {
        const { assert!(LANES == 8) }
        for how in ["alike", "pitch", "outputs"] {
            for lanes in 2..=LANES {
                let words = split(how, lanes);
                assert_eq!(Layout::read(&words).write(), words, "{lanes} {how}");
            }
            let more = Layout::read(&split(how, LANES + 1)).write();
            assert_eq!(more, split(how, LANES), "{how}");
        }
    }

    #[test]
    fn a_vst3_is_kept_as_one_and_what_has_no_format_we_know_is_passed_by() {
        let words = OLDER.replace("\"clap\"", "\"vst3\"");
        let layout = Layout::parse(&words);
        let step = layout.steps().next().expect("it has one");
        assert_eq!(step.which.format, Format::Vst3);
        let words: Value = serde_json::from_str(&words).unwrap();
        assert_eq!(layout.write(), words);
        let words = OLDER.replace("\"clap\"", "\"lv2\"");
        assert_eq!(Layout::parse(&words).steps().count(), 0);
    }
}
