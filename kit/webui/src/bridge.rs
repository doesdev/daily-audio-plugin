//! What the page and the plugin say to each other, as JSON. The page
//! names a setting by the id hosts know it by; everything in here that
//! reaches Rust is an index into the spec.
//!
//! To the page: `hello` (the spec and every value, once it is ready),
//! `signal` (the sound itself, while audio runs), `presets` (the files),
//! `learn` (which controller each setting has learned),
//! `sends` (whose sound goes where),
//! `state` (settings moved outside the page) and `meters`. From the
//! page: `ready`, `blur`, and a gesture on a setting as `begin`, `set`
//! and `end`.

use crate::spread::Band;
use kit::made;
use kit::send::Stands;
use kit::{Kind, Param, Rule, Spec};
use serde_json::{Value, json};
use std::borrow::Cow;

/// The protocol's version, for a page to check against its own.
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// The page has loaded and wants its hello.
    Ready,
    /// The page is done with the keyboard: give focus back to the host,
    /// so its shortcuts work.
    Blur,
    /// A gesture on a setting starts or ends, for host automation.
    Begin(usize),
    End(usize),
    /// A setting's new normalized value.
    Set(usize, f64),
}

/// The least and the most a page may ask its view to be zoomed by.
pub const ZOOMS: (f64, f64) = (0.5, 4.0);

/// How much a page a product brings asks the whole view to be zoomed
/// by, to fill its window (`attach({ size })` in the kit's page code),
/// held within `ZOOMS`; `None` for any other message. The editor does
/// it and tells nobody: it is no setting and no gesture.
pub fn zoom(text: &str) -> Option<f64> {
    let msg: Value = serde_json::from_str(text).ok()?;
    if msg.get("type")?.as_str()? != "zoom" {
        return None;
    }
    let value = msg.get("value")?.as_f64().filter(|v| v.is_finite())?;
    Some(value.clamp(ZOOMS.0, ZOOMS.1))
}

/// Whether the page asks for the folder of a person's own themes to be
/// opened. It never says which folder: only the plugin knows that.
pub fn opens_themes(text: &str) -> bool {
    serde_json::from_str::<Value>(text)
        .is_ok_and(|msg| msg.get("type").and_then(Value::as_str) == Some("themes-open"))
}

/// Whether the page asks for the whole screen, or to be put back.
pub fn full(text: &str) -> Option<bool> {
    let msg: Value = serde_json::from_str(text).ok()?;
    (msg.get("type")?.as_str()? == "full").then_some(())?;
    msg.get("on")?.as_bool()
}

/// Says that the page can have the whole screen, and whether it does.
pub fn told_full(on: bool) -> String {
    json!({ "type": "full", "on": on }).to_string()
}

/// An action from the page, or `None` for anything malformed or aimed
/// at something the page may not change.
pub fn parse(spec: &Spec, text: &str) -> Option<Action> {
    let msg: Value = serde_json::from_str(text).ok()?;
    let settable = |v: &Value| spec.setting_of(u32::try_from(v.as_u64()?).ok()?);

    match msg.get("type")?.as_str()? {
        "ready" => Some(Action::Ready),
        "blur" => Some(Action::Blur),
        "begin" => settable(msg.get("id")?).map(Action::Begin),
        "end" => settable(msg.get("id")?).map(Action::End),
        "set" => {
            let index = settable(msg.get("id")?)?;
            let value = msg.get("value")?.as_f64().filter(|v| v.is_finite())?;
            Some(Action::Set(index, value.clamp(0.0, 1.0)))
        }
        _ => None,
    }
}

fn describe(p: &Param) -> Value {
    let mut row = json!({
        "id": p.id,
        "key": p.key,
        "title": p.title,
        "short": p.short,
        "group": p.group,
        "about": p.about,
        "default": p.default_norm(),
        "unsaid": p.unsaid_norm(),
        "steps": p.steps(),
        "floor": p.floor,
    });
    let more = match p.kind {
        Kind::List(choices) => json!({ "kind": "list", "choices": choices }),
        Kind::Range {
            lo,
            hi,
            step,
            decimals,
            unit,
            skew,
        } => json!({
            "kind": "range",
            "lo": lo,
            "hi": hi,
            "step": step,
            "decimals": decimals,
            "unit": unit,
            "skew": skew,
        }),
        Kind::Level => json!({ "kind": "meter", "meter": "level" }),
        Kind::Fraction => json!({ "kind": "meter", "meter": "fraction" }),
    };
    if let (Some(row), Some(more)) = (row.as_object_mut(), more.as_object()) {
        row.extend(more.clone());
    }
    row
}

fn texts(rows: &[Param], values: &[f64]) -> Vec<String> {
    rows.iter()
        .zip(values)
        .map(|(p, &v)| p.display(v))
        .collect()
}

/// Everything the page needs to draw itself. `values` holds every
/// setting, then every meter.
pub fn hello(spec: &Spec, values: &[f64]) -> String {
    let (settings, meters) = values.split_at(spec.params.len().min(values.len()));
    json!({
        "type": "hello",
        "version": VERSION,
        "name": spec.info.name,
        "vendor": spec.info.vendor,
        "build": spec.info.version,
        "size": [spec.info.size.0, spec.info.size.1],
        "own": spec.own,
        "sender": spec.sender,
        "params": spec.params.iter().map(describe).collect::<Vec<_>>(),
        "meters": spec.meters.iter().map(describe).collect::<Vec<_>>(),
        "values": settings,
        "texts": texts(spec.params, settings),
        "levels": meters,
        "levelTexts": texts(spec.meters, meters),
    })
    .to_string()
}

/// What the page before this one left for it (`kit::Steps`), as it
/// was given.
pub fn steps(kept: &str) -> String {
    format!(r#"{{"type":"steps","data":{kept}}}"#)
}

/// Settings changed outside the page, by automation or the host.
pub fn state(spec: &Spec, values: &[f64]) -> String {
    json!({
        "type": "state",
        "values": values,
        "texts": texts(spec.params, values),
    })
    .to_string()
}

/// The meters as values and as the text the host shows for them, and
/// when they were read, `at` ms after the editor opened: they are read
/// on a timer that keeps poor time, and not said while none has moved,
/// so a page cannot tell from how many it has had how long ago one was.
pub fn meters(spec: &Spec, values: &[f64], at: u64) -> String {
    json!({
        "type": "meters",
        "at": at,
        "levels": values,
        "levelTexts": texts(spec.meters, values),
    })
    .to_string()
}

/// What the meters were before the page was there to be told
/// (`kit::past`), oldest first: when each was, in ms after the editor
/// opened, which for these is mostly before it. `None` where nothing
/// was kept.
pub fn before(was: &[kit::past::Was], at: u64) -> Option<String> {
    if was.is_empty() {
        return None;
    }
    let when: Vec<i64> = was.iter().map(|w| at as i64 - i64::from(w.ago)).collect();
    // As near as a hundredth of a decibel.
    let near = |v: &f32| (f64::from(*v) * 10_000.0).round() / 10_000.0;
    let levels: Vec<Vec<f64>> = was
        .iter()
        .map(|w| w.meters.iter().map(near).collect())
        .collect();
    Some(json!({ "type": "before", "at": when, "levels": levels }).to_string())
}

/// Where the host's song is, for a page that shows it. `heard` is
/// whether the host still runs the plugin: one that has stopped doing
/// so is not playing, whatever it last said.
pub fn song(now: &kit::song::Now, heard: bool) -> String {
    json!({
        "type": "song",
        "playing": now.playing && heard,
        "recording": now.recording && heard,
        "looping": now.looping,
        "tempo": now.tempo,
        "beats": now.beats,
        "bar": now.bar,
        "bars": now.bars,
        "signature": now.signature.map(|(top, under)| [top, under]),
    })
    .to_string()
}

/// What the plugin's own side said, for its page: the JSON it gave,
/// or its words as text if they were not JSON.
pub fn side(said: &str) -> String {
    let data = serde_json::from_str::<Value>(said).unwrap_or_else(|_| json!(said));
    json!({ "type": "side", "data": data }).to_string()
}

/// What the plugin's own side has meters say in place of their
/// numbers, by the meter's key: every one it has named, so a meter
/// that is not here says its own number again.
pub fn says(words: &[(String, String)]) -> String {
    let texts: serde_json::Map<String, Value> = words
        .iter()
        .map(|(key, said)| (key.clone(), json!(said)))
        .collect();
    json!({ "type": "says", "texts": texts }).to_string()
}

/// Which controller each setting has learned, by the setting's id, and
/// the id of the one waiting for a controller to be moved, those a
/// press of theirs turns over, and what a new instance starts with:
/// by id, a controller and whether it is pressed.
pub fn learn(spec: &Spec, learn: &kit::Learn) -> String {
    let map: serde_json::Map<String, Value> = spec
        .params
        .iter()
        .enumerate()
        .filter_map(|(index, p)| Some((p.id.to_string(), json!(learn.cc(index)?))))
        .collect();
    let presses: Vec<u32> = (spec.params.iter().enumerate())
        .filter(|&(index, _)| learn.presses(index))
        .map(|(_, p)| p.id)
        .collect();
    let waiting = learn
        .waiting()
        .and_then(|index| spec.params.get(index))
        .map(|p| p.id);
    let start = |(index, cc): (usize, u8)| {
        let said = json!([cc & !kit::PRESSES, cc & kit::PRESSES != 0]);
        Some((spec.params.get(index)?.id.to_string(), said))
    };
    let starts: serde_json::Map<String, Value> =
        learn.starts().into_iter().filter_map(start).collect();
    json!({
        "type": "learn", "waiting": waiting, "map": map, "presses": presses, "starts": starts,
    })
    .to_string()
}

/// Linking as the page shows it: this instance's number, the group
/// of each of its linked settings by id, and every other instance
/// with the group of each of its settings by key. `everywhere` is which
/// of a person's standing rules hold. `keeps` is the ids of
/// those whose link keeps its distance, and of a peer whether it knows
/// of such links; `alone` is those being moved without the others.
/// Numbers this large go as text, since a page's numbers
/// cannot hold them all.
pub fn links(spec: &Spec, links: &kit::Links) -> String {
    let groups: serde_json::Map<String, Value> = spec
        .params
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match links.group(i) {
            0 => None,
            group => Some((p.id.to_string(), json!(group.to_string()))),
        })
        .collect();
    let keeps: Vec<u32> = spec
        .params
        .iter()
        .enumerate()
        .filter(|(i, _)| kit::link::keeps_distance(links.group(*i)))
        .map(|(_, p)| p.id)
        .collect();
    let alone: Vec<u32> = spec
        .params
        .iter()
        .enumerate()
        .filter(|(i, _)| links.is_alone(*i))
        .map(|(_, p)| p.id)
        .collect();
    let peers: Vec<Value> = links
        .peers()
        .into_iter()
        .map(|peer| {
            let keys: serde_json::Map<String, Value> = peer
                .keys
                .into_iter()
                .map(|(key, group)| (key, json!(group.to_string())))
                .collect();
            json!({
                "uid": peer.uid.to_string(),
                "name": peer.name,
                "track": peer.track,
                "keeps": peer.keeps,
                "called": peer.called,
                "order": peer.order,
                "colour": peer.colour.map(|rgb| format!("#{rgb:06x}")),
                "keys": keys,
            })
        })
        .collect();
    let rules =
        Rule::ALL.map(|rule| (rule.name().to_string(), json!(links.everywhere.is_on(rule))));
    let rules: serde_json::Map<String, Value> = rules.into_iter().collect();
    json!({
        "type": "links",
        "me": links.uid().to_string(),
        "groups": groups,
        "keeps": keeps,
        "alone": alone,
        "peers": peers,
        "everywhere": rules,
    })
    .to_string()
}

// A row of another instance, as `describe` has one of this one's, but
// that its default is in its own terms.
fn told_row(row: &kit::look::Row) -> Value {
    let mut said = json!({
        "key": row.key,
        "title": row.title,
        "group": row.group,
        "default": row.default,
        "floor": row.floor,
    });
    let more = match row.number() {
        None => json!({ "kind": "list", "choices": row.choices }),
        Some(Kind::Range {
            lo,
            hi,
            step,
            decimals,
            skew,
            ..
        }) => json!({
            "kind": "range",
            "lo": lo,
            "hi": hi,
            "step": step,
            "decimals": decimals,
            "unit": row.unit,
            "skew": skew,
        }),
        Some(Kind::Level) => json!({ "kind": "level" }),
        Some(_) => json!({ "kind": "fraction" }),
    };
    if let (Some(said), Some(more)) = (said.as_object_mut(), more.as_object()) {
        said.extend(more.clone());
    }
    said
}

/// What is new of the other instances (`kit::others`), for a page that
/// shows them: of each its number, and of what has changed its rows
/// (settings, then meters), where each setting stands and what each
/// meter reads.
pub fn others(news: &[kit::others::News]) -> String {
    let list: Vec<Value> = news
        .iter()
        .map(|one| {
            let mut said = json!({ "uid": one.uid.to_string() });
            if let Some(rows) = &one.rows {
                let (meters, settings): (Vec<_>, Vec<_>) = rows.iter().partition(|row| row.meter);
                said["own"] = json!(one.own);
                said["rows"] = settings.into_iter().map(told_row).collect();
                said["meters"] = meters.into_iter().map(told_row).collect();
            }
            if let Some(values) = &one.values {
                said["values"] = json!(values);
            }
            if let Some(levels) = &one.levels {
                said["levels"] = json!(levels);
            }
            // In two halves, as they are drawn; whole numbers.
            if let Some(heard) = &one.heard {
                let whole: Vec<i64> = heard.iter().map(|db| *db as i64).collect();
                let (came, went) = whole.split_at(whole.len() / 2);
                said["heard"] = json!([came, went]);
            }
            said
        })
        .collect();
    json!({ "type": "others", "list": list }).to_string()
}

fn named(of: &kit::Named) -> Value {
    json!({ "called": of.name, "track": of.track, "name": of.plugin })
}

// What a sidechain can take that no plugin sends.
fn made_here() -> Value {
    let all = made::all();
    let words = |ids: &[u64]| ids.iter().map(u64::to_string).collect::<Vec<_>>();
    json!({
        "notes": all.notes.to_string(),
        "lengths": all.lengths,
        "pulses": all.pulses.iter()
            .map(|(name, ids)| json!({ "name": name, "ids": words(ids) }))
            .collect::<Vec<_>>(),
    })
}

/// What this instance sends and takes as the page shows it: what it is
/// called, who takes its sound, whose sound each of its sidechains
/// takes and how that stands, how late it is in ms, and everyone it
/// could take from. Numbers this large go as text, as in `links`.
pub fn sends(told: &kit::send::Told, rate: f32) -> String {
    let taken: Vec<Value> = told
        .taken
        .iter()
        .map(|one| {
            let ms = one.late as f64 * 1000.0 / f64::from(rate.max(1.0));
            let mut row = named(&one.named);
            row["uid"] = json!(one.owner.to_string());
            row["id"] = json!(one.id.to_string());
            row["stands"] = json!(match one.stands {
                Stands::Unset => "unset",
                Stands::Away => "away",
                Stands::Quiet => "quiet",
                Stands::Apart => "apart",
                Stands::Taking => "taking",
            });
            row["late"] = json!((ms * 10.0).round() / 10.0);
            row["made"] = json!(made::is(one.id));
            row
        })
        .collect();
    let offered: Vec<Value> = told
        .offered
        .iter()
        .map(|one| {
            let mut row = named(&one.named);
            row["uid"] = json!(one.owner.to_string());
            row["id"] = json!(one.id.to_string());
            row
        })
        .collect();
    json!({
        "type": "sends",
        "called": told.name,
        "track": told.track,
        "sending": told.sending,
        "shut": told.shut,
        "takers": told.taken_by.iter().map(named).collect::<Vec<_>>(),
        "taken": taken,
        "offered": offered,
        "made": (!told.taken.is_empty()).then(made_here),
    })
    .to_string()
}

/// A sample is sent as a whole number of this many to full scale: it
/// is shorter to write than a fraction, and fine enough to draw.
pub const SIGNAL_SCALE: f32 = 16384.0;

/// How many samples have clipped: coming in and going out since the
/// editor opened, and going out before it did. With it how loud the two
/// are on average (`Scope::averages`).
#[derive(Clone, Copy, Default)]
pub struct Clips {
    pub means: [f32; 2],
    pub came: u64,
    pub went: u64,
    pub shut: u64,
}

/// How much of each step of pitch is on the sides, the bands under it,
/// and what was there before a guard, where one works.
pub type Spread<'a> = (&'a [i32], &'a [Band], Option<&'a [i32]>);

/// The sound itself: the latest samples that came in and went out,
/// oldest first, at `rate`, each mixed to one channel, and `side`,
/// half of what the left going out has that the right has not: the
/// left is `output + side` and the right `output - side`. `at` is how
/// many samples of sound have ever gone by, so the page can tell
/// which of these are new since the last it was sent. `alike` is how
/// alike the left and the right are as the plugin measured it from
/// every sample (`Scope::alike`), where it has two channels out, with
/// how far the sound leans to the right, in dB (`Scope::leans`), and
/// `clipped` how many samples have clipped (`Clips`).
/// `spread`, when it is given, how much of each step of pitch is on
/// the sides (`spread::Spread`), and with it, for each of its wider
/// bands, how alike the two sides are and how far they lean
/// (`Spread::bands`), and `before`, where there is a guard for bass on
/// the sides at work, how much was on them going into it. `followed`, when it is given, is how
/// loud what a plugin with a sidechain follows is at each of the
/// same steps, in dB (`Spread::levels`). `halves` is the middle, the sides,
/// the left and the right of each way of the main equaliser, in the order
/// of `around`'s. `thirds`, when it is given, is how much power what came in
/// has in each third of an octave, in the middle and on the sides
/// (`thirds::Thirds`).
#[allow(clippy::too_many_arguments)]
pub fn signal(
    rate: f32,
    at: u64,
    input: &[f32],
    output: &[f32],
    apart: &[f32],
    alike: Option<[f32; 2]>,
    clipped: Clips,
    spread: Option<Spread>,
    followed: Option<&[i32]>,
    around: &[(&str, Vec<Vec<i32>>)],
    parted: &[(&str, Vec<Vec<i32>>)],
    halves: &[Vec<Vec<i32>>],
    level: Option<(&str, usize, [Option<f32>; 2])>,
    matched: Option<[f32; 2]>,
    thirds: Option<[Vec<i32>; 2]>,
    beside: Vec<serde_json::Value>,
) -> String {
    let whole = |samples: &[f32]| -> Vec<i32> {
        samples
            .iter()
            .map(|s| (s.clamp(-2.0, 2.0) * SIGNAL_SCALE).round() as i32)
            .collect()
    };
    let mut told = json!({
        "type": "signal",
        "rate": rate,
        "at": at,
        "scale": SIGNAL_SCALE,
        "input": whole(input),
        "output": whole(output),
        "side": whole(apart),
        "clipped": clipped.went,
        "clippedIn": clipped.came,
        "clippedShut": clipped.shut,
        "means": clipped.means.map(|db| (db as f64 * 10.0).round() / 10.0),
    });
    // To a thousandth: finer than either is read.
    let fine = |both: [f32; 2]| both.map(|v| (v as f64 * 1000.0).round() / 1000.0);
    if let Some(both) = alike {
        let [alike, leans] = fine(both);
        (told["alike"], told["leans"]) = (json!(alike), json!(leans));
    }
    if let Some((spread, bands, before)) = spread {
        told["spread"] = json!(spread);
        told["before"] = json!(before);
        told["bands"] = bands.iter().map(|band| json!(band.map(fine))).collect();
    }
    if let Some(followed) = followed {
        told["followed"] = json!(followed);
    }
    if !around.is_empty() {
        told["around"] = around
            .iter()
            .map(|(set, ways)| (set.to_string(), json!(ways)))
            .collect::<serde_json::Map<_, _>>()
            .into();
    }
    if !parted.is_empty() {
        told["parted"] = parted
            .iter()
            .map(|(set, two)| (set.to_string(), json!(two)))
            .collect::<serde_json::Map<_, _>>()
            .into();
    }
    if !halves.is_empty() {
        told["halves"] = json!(halves);
    }
    if let Some((set, band, both)) = level {
        let [db, found] = both.map(|db| db.map(|db| (db as f64 * 10.0).round() / 10.0));
        told["level"] = json!({ "set": set, "band": band + 1, "db": db });
        if found.is_some() {
            told["level"]["found"] = json!(found);
        }
    }
    // Both in dB, for a level to be set by once.
    if let Some(both) = matched {
        told["matched"] = json!(both.map(|db| (db as f64 * 100.0).round() / 100.0));
    }
    if let Some(thirds) = thirds {
        told["thirds"] = json!(thirds);
    }
    if !beside.is_empty() {
        told["beside"] = beside.into();
    }
    told.to_string()
}

/// The kit's own page, the same for every plugin.
const KIT: [kit::Asset; 10] = [
    (
        "/index.html",
        "text/html",
        include_str!("../../ui/index.html"),
    ),
    (
        "/kit/fonts.css",
        "text/css",
        include_str!("../../ui/fonts.css"),
    ),
    (
        "/kit/look.css",
        "text/css",
        include_str!("../../ui/look.css"),
    ),
    (
        "/kit/page.css",
        "text/css",
        include_str!("../../ui/page.css"),
    ),
    ("/kit/kit.css", "text/css", include_str!("../../ui/kit.css")),
    (
        "/kit/kit.js",
        "text/javascript",
        include_str!("../../ui/kit.js"),
    ),
    (
        "/kit/limit.js",
        "text/javascript",
        include_str!("../../ui/limit.js"),
    ),
    (
        "/kit/sound-file.js",
        "text/javascript",
        include_str!("../../ui/sound-file.js"),
    ),
    (
        "/kit/sound.js",
        "text/javascript",
        include_str!("../../ui/sound.js"),
    ),
    (
        "/kit/tone.js",
        "text/javascript",
        include_str!("../../ui/tone.js"),
    ),
];

/// The file of the page at `path` as (MIME type, text): the plugin's
/// own first, so it may replace any of the kit's.
pub fn asset(spec: &Spec, path: &str) -> Option<(&'static str, Cow<'static, str>)> {
    let path = if path == "/" { "/index.html" } else { path };
    spec.assets
        .iter()
        .chain(&KIT)
        .find(|(p, _, _)| *p == path)
        .map(|&(_, kind, body)| (kind, Cow::Borrowed(body)))
}

/// Every path the page can be asked for.
pub fn paths(spec: &Spec) -> Vec<&'static str> {
    let mut paths: Vec<_> = spec.assets.iter().chain(&KIT).map(|a| a.0).collect();
    paths.sort_unstable();
    paths.dedup();
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::{Info, Role, list, meter, range};

    const INFO: Info = Info {
        name: "Thing",
        vendor: "kit",
        url: "",
        description: "",
        version: "1.2.3",
        clap_id: "dev.kit.thing",
        vst3_processor: [0; 4],
        vst3_controller: [1; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1, 1),
        min_size: (1, 1),
    };
    const SPEC: Spec = Spec {
        info: &INFO,
        params: &[
            range(4, "time", "Time", "Delay", (0.0, 500.0, 120.0), "ms")
                .step(5.0)
                .decimals(0)
                .about("How far behind the echo runs"),
            list(9, "mode", "Mode", "Delay", &["Tape", "Clean"], 0),
        ],
        own: 2,
        sender: false,
        meters: &[meter(2, "out", "Output")],
        assets: &[("/main.js", "text/javascript", "export default 1")],
        themes: &[],
        key_in: 0,
        keys: 0,
        category: kit::Category::Other,
        reopened: |_, _| {},
        try_out: |_, _| None,
        carries: None,
    };

    #[test]
    fn a_page_is_told_what_the_meters_were_before_it_and_when() {
        let was = |ago, meters: &[f32]| kit::past::Was {
            ago,
            meters: meters.to_vec(),
        };
        let told = before(&[was(1500, &[0.123_456, 1.0]), was(40, &[0.5, 0.0])], 60);
        let told: serde_json::Value = serde_json::from_str(&told.unwrap()).unwrap();
        assert_eq!(told["type"], "before");
        // By the clock the meters go by, on which most of it is less
        // than nothing: before the editor opened.
        assert_eq!(told["at"], json!([-1440, 20]));
        assert_eq!(told["levels"], json!([[0.1235, 1.0], [0.5, 0.0]]));
        assert_eq!(before(&[], 60), None);
    }

    #[test]
    fn parses_actions_by_host_id() {
        let cases = [
            (r#"{"type":"ready"}"#, Some(Action::Ready)),
            (r#"{"type":"blur"}"#, Some(Action::Blur)),
            (r#"{"type":"begin","id":9}"#, Some(Action::Begin(1))),
            (r#"{"type":"end","id":4}"#, Some(Action::End(0))),
            (
                r#"{"type":"set","id":9,"value":0.25}"#,
                Some(Action::Set(1, 0.25)),
            ),
            (
                r#"{"type":"set","id":4,"value":7}"#,
                Some(Action::Set(0, 1.0)),
            ),
            // A meter, an id no setting has, and junk.
            (r#"{"type":"set","id":2,"value":1}"#, None),
            (r#"{"type":"set","id":0,"value":1}"#, None),
            (r#"{"type":"set","id":4}"#, None),
            (r#"{"type":"set","id":4,"value":"loud"}"#, None),
            (r#"{"type":"launch"}"#, None),
            ("junk", None),
        ];

        for (text, want) in cases {
            assert_eq!(parse(&SPEC, text), want, "{text}");
        }
    }

    #[test]
    fn hello_carries_the_spec_and_every_value() {
        let values = [0.24, 1.0, 0.5];
        let msg: Value = serde_json::from_str(&hello(&SPEC, &values)).expect("json");

        assert_eq!(
            (&msg["type"], &msg["version"]),
            (&json!("hello"), &json!(VERSION))
        );
        assert_eq!(
            (&msg["name"], &msg["build"]),
            (&json!("Thing"), &json!("1.2.3"))
        );
        let time = &msg["params"][0];
        assert_eq!(
            (
                &time["id"],
                &time["key"],
                &time["kind"],
                &time["unit"],
                &time["steps"]
            ),
            (
                &json!(4),
                &json!("time"),
                &json!("range"),
                &json!("ms"),
                &json!(100)
            )
        );
        assert_eq!(time["about"], "How far behind the echo runs");
        assert_eq!(msg["params"][1]["choices"], json!(["Tape", "Clean"]));
        assert_eq!(msg["meters"][0]["meter"], "level");
        assert_eq!(msg["values"], json!([0.24, 1.0]));
        assert_eq!(msg["texts"], json!(["120 ms", "Clean"]));
        assert_eq!(msg["levels"], json!([0.5]));
        assert_eq!(msg["levelTexts"], json!(["-30 dB"]));
    }

    #[test]
    fn state_and_meters_carry_the_hosts_text() {
        let state: Value = serde_json::from_str(&state(&SPEC, &[0.0, 0.0])).expect("json");
        let meters: Value = serde_json::from_str(&meters(&SPEC, &[0.0], 47)).expect("json");

        assert_eq!(state["texts"], json!(["0 ms", "Tape"]));
        assert_eq!(meters["levelTexts"], json!(["silent"]));
        assert_eq!(meters["at"], json!(47), "and when they were read");
    }

    #[test]
    fn a_level_over_full_scale_reaches_the_page_as_it_is() {
        let over: Value = serde_json::from_str(&meters(&SPEC, &[1.2], 94)).expect("json");

        assert_eq!(over["levels"], json!([1.2]));
        assert_eq!(over["levelTexts"], json!(["+12.0 dB"]));
    }

    #[test]
    fn a_page_may_ask_for_the_themes_folder_and_names_no_other() {
        assert!(opens_themes(r#"{"type":"themes-open"}"#));
        assert!(opens_themes(
            r#"{"type":"themes-open","dir":"C:\\elsewhere"}"#
        ));
        for text in [r#"{"type":"themes"}"#, "themes-open", "", "[]"] {
            assert!(!opens_themes(text), "{text}");
        }
    }

    #[test]
    fn a_page_asks_for_the_whole_screen_and_to_be_put_back() {
        let cases = [
            (r#"{"type":"full","on":true}"#, Some(true)),
            (r#"{"type":"full","on":false}"#, Some(false)),
            (r#"{"type":"full"}"#, None),
            (r#"{"type":"full","on":1}"#, None),
            (r#"{"type":"zoom","on":true}"#, None),
            ("full", None),
        ];
        for (text, want) in cases {
            assert_eq!(full(text), want, "{text}");
        }
        assert_eq!(told_full(true), r#"{"on":true,"type":"full"}"#);
    }

    #[test]
    fn a_page_may_ask_its_view_to_be_zoomed_and_only_within_reason() {
        let cases = [
            (r#"{"type":"zoom","value":1.25}"#, Some(1.25)),
            (r#"{"type":"zoom","value":0.01}"#, Some(0.5)),
            (r#"{"type":"zoom","value":40}"#, Some(4.0)),
            (r#"{"type":"zoom","value":"big"}"#, None),
            (r#"{"type":"zoom"}"#, None),
            (r#"{"type":"set","id":1,"value":1.25}"#, None),
            ("zoom", None),
        ];
        for (said, want) in cases {
            assert_eq!(zoom(said), want, "{said}");
        }
    }

    #[test]
    fn serves_the_kits_page_and_the_plugins_files() {
        let cases = [
            ("/", Some("text/html")),
            ("/index.html", Some("text/html")),
            ("/kit/kit.js", Some("text/javascript")),
            ("/kit/kit.css", Some("text/css")),
            ("/kit/page.css", Some("text/css")),
            ("/kit/look.css", Some("text/css")),
            ("/kit/limit.js", Some("text/javascript")),
            ("/kit/sound.js", Some("text/javascript")),
            ("/kit/sound-file.js", Some("text/javascript")),
            ("/kit/tone.js", Some("text/javascript")),
            ("/kit/fonts.css", Some("text/css")),
            ("/main.js", Some("text/javascript")),
            ("/test.js", None),
            ("/../Cargo.toml", None),
        ];

        for (path, want) in cases {
            assert_eq!(asset(&SPEC, path).map(|a| a.0), want, "{path}");
        }
        assert_eq!(asset(&SPEC, "/main.js").unwrap().1, "export default 1");
    }

    #[test]
    fn a_page_is_told_which_sender_a_sidechain_takes_and_how_late_it_is() {
        use kit::send::{Named, Offered, Stands, Taken, Told};
        let kick = Named {
            name: "The kick".into(),
            track: "Kick".into(),
            plugin: "Kit Send".into(),
        };
        let told = Told {
            track: "Bass".into(),
            taken: vec![Taken {
                owner: 11,
                id: u64::MAX,
                named: kick.clone(),
                stands: Stands::Taking,
                late: 64,
            }],
            offered: vec![Offered {
                owner: 11,
                id: u64::MAX,
                named: kick,
            }],
            ..Told::default()
        };
        let said: Value = serde_json::from_str(&sends(&told, 48_000.0)).unwrap();
        // The same instance in both, and numbers no page can round.
        assert_eq!(said["taken"][0]["uid"], said["offered"][0]["uid"]);
        assert_eq!(said["taken"][0]["id"], u64::MAX.to_string());
        assert_eq!(said["taken"][0]["stands"], "taking");
        assert_eq!(said["taken"][0]["late"], 1.3);
        assert_eq!(said["offered"][0]["called"], "The kick");
        assert_eq!(said["track"], "Bass");
        assert_eq!(said["sending"], false);
        assert_eq!(said["taken"][0]["made"], false);
    }

    #[test]
    fn a_page_with_a_sidechain_is_told_what_can_be_made_for_it() {
        use kit::send::{Taken, Told};
        let say = |told: &Told| -> Value { serde_json::from_str(&sends(told, 48_000.0)).unwrap() };
        assert_eq!(say(&Told::default())["made"], Value::Null);
        let one = kit::made::all().pulses[3].1[1];
        let told = Told {
            taken: vec![Taken {
                owner: one,
                id: one,
                ..Taken::default()
            }],
            ..Told::default()
        };
        let said = say(&told);
        assert_eq!(said["taken"][0]["made"], true);
        let made = &said["made"];
        assert_eq!(made["notes"], kit::made::NOTES.to_string());
        assert_eq!(made["lengths"], json!(kit::made::all().lengths));
        assert_eq!(made["pulses"][3]["name"], "1/4");
        // Numbers in words, as a sender's are, and the same ones.
        assert_eq!(made["pulses"][3]["ids"][1], said["taken"][0]["uid"]);
    }
}
