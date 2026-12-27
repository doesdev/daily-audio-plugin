//! A whole channel of another song, as steps: every plugin of ours that
//! was on it when that song was last saved, as each was set. What was in
//! a Kit Chain there is laid out as steps of its own, other makers'
//! plugins and all, so that nothing is a chain within a chain.

use crate::crew::Crew;
use crate::layout::{Item, Layout, Which};
use crate::side::{CARRIES, inside, is_own, read};
use crate::worn::Wear;
use kit_hold::Format;
use kit_webui::songs::{self, Channel, Kept, Order};
use kit_webui::vstpreset;
use serde_json::{Value, json};
use std::path::Path;

// The one plugin of ours whose own settings are of what it sends.
const SENDER: &str = "Kit Send";

fn id_of(channel: &Channel) -> String {
    format!("{}/{}", channel.song, channel.channel)
}

fn in_words(kept: &Kept) -> String {
    let within = match is_own(&kept.preset.class) {
        true => (CARRIES.words)(&kit::state::kept(&kept.preset.state)),
        false => String::new(),
    };
    match within.is_empty() {
        true => kept.name.clone(),
        false => format!("{} ({within})", kept.name),
    }
}

/// Every channel there is anything kept of, for a page to list.
pub fn told(root: Option<&Path>) -> Value {
    let all = root.map(songs::channels).unwrap_or_default();
    let row = |channel: &Channel| {
        let plugins: Vec<String> = channel.all.iter().map(in_words).collect();
        json!({
            "id": id_of(channel),
            "song": channel.song,
            "channel": channel.channel,
            "at": channel.at,
            "plugins": plugins,
            "ordered": channel.order == Order::Made,
            "left": channel.left,
        })
    };
    let all: Vec<Value> = all.iter().map(row).collect();
    json!({ "kind": "channels", "all": all })
}

/// The channel a page asks for by its id, if it is still there.
pub fn find(root: Option<&Path>, id: &str) -> Option<Channel> {
    let all = songs::channels(root?);
    all.into_iter().find(|channel| id_of(channel) == id)
}

// The plugin on this computer that `kept` is of, and what it saved as
// that format has it. Its CLAP and its VST3 save the same, so either
// will do.
fn found(crew: &Crew, kept: &Kept) -> Result<(Value, Vec<u8>), String> {
    let name = kept.plugin();
    let which = |format| Which {
        file: name.into(),
        format,
        ..Which::default()
    };
    let mut both = [Format::Clap, Format::Vst3].into_iter();
    let here = both.find(|format| crew.shop().find(&which(*format)).is_some());
    let format = here.unwrap_or_default();
    let mut said = inside(crew, name, format);
    if let Some(why) = said["trouble"].as_str() {
        return Err(why.to_string());
    }
    let all = said["all"].as_array_mut().into_iter().flatten();
    let mut all = all.filter(|one| one["plugin"] == name || one["name"] == name);
    let Some(one) = all.next() else {
        return Err("Its file has another plugin in it".into());
    };
    let mut preset = kept.preset.clone();
    if name != SENDER {
        preset.state = kit::state::without_sending(&preset.state);
    }
    let state = match format {
        Format::Clap => preset.state,
        // What a held VST3 saves is a preset's file.
        Format::Vst3 => vstpreset::encode(&preset),
    };
    Ok((one.take(), state))
}

/// The channel as a chain of its own, numbered past what this one and
/// its page have had, with what each step saved kept for when it is
/// laid. A page says what it has had, as it may be ahead.
pub fn brought(crew: &mut Crew, channel: &Channel, past: u32) -> Value {
    let mut whole = Layout::default();
    let mut states = Vec::new();
    let mut not = Vec::new();
    for kept in &channel.all {
        let (layout, mut saved) = match is_own(&kept.preset.class) {
            true => read(&kit::state::kept(&kept.preset.state)),
            false => match found(crew, kept) {
                Ok((which, state)) => {
                    let layout = Layout::read(&json!({ "steps": [which] }));
                    let key = layout.last;
                    (layout, vec![(key, state)])
                }
                Err(why) => {
                    not.push(json!({ "name": kept.name, "why": why }));
                    continue;
                }
            },
        };
        let (mut layout, now) = layout.numbered_past(whole.last);
        if !is_own(&kept.preset.class) {
            // As it was there, and not made as loud as what goes in.
            for item in &mut layout.items {
                if let Item::Step(step) = item {
                    step.wear = Wear {
                        matched: false,
                        ..Wear::default()
                    };
                }
            }
        }
        saved.retain_mut(|(key, _)| now.get(key).map(|now| *key = *now).is_some());
        states.extend(saved);
        whole.items.extend(layout.items);
        whole.last = layout.last;
    }
    crew.counts_past(past);
    let chain = crew.take_in(&whole, states).write();
    json!({
        "kind": "brought",
        "id": id_of(channel),
        "past": past,
        "song": channel.song,
        "channel": channel.channel,
        "chain": chain,
        "not": not,
        "ordered": channel.order == Order::Made,
        "left": channel.left,
    })
}
