//! What the page and the plugin say to each other, as JSON. The page
//! names a setting by the id hosts know it by; everything in here that
//! reaches Rust is an index into the spec.
//!
//! To the page: `hello` (the spec and every value, once it is ready),
//! `signal` (the sound itself, while audio runs), `presets` (the files),
//! `learn` (which controller each setting has learned),
//! `state` (settings moved outside the page) and `meters`. From the
//! page: `ready`, `blur`, and a gesture on a setting as `begin`, `set`
//! and `end`.

use kit::{Kind, Param, Spec};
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
        "params": spec.params.iter().map(describe).collect::<Vec<_>>(),
        "meters": spec.meters.iter().map(describe).collect::<Vec<_>>(),
        "values": settings,
        "texts": texts(spec.params, settings),
        "levels": meters,
        "levelTexts": texts(spec.meters, meters),
    })
    .to_string()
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

/// The meters as values and as the text the host shows for them.
pub fn meters(spec: &Spec, values: &[f64]) -> String {
    json!({
        "type": "meters",
        "levels": values,
        "levelTexts": texts(spec.meters, values),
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
/// the id of the one waiting for a controller to be moved.
pub fn learn(spec: &Spec, learn: &kit::Learn) -> String {
    let map: serde_json::Map<String, Value> = spec
        .params
        .iter()
        .enumerate()
        .filter_map(|(index, p)| Some((p.id.to_string(), json!(learn.cc(index)?))))
        .collect();
    let waiting = learn
        .waiting()
        .and_then(|index| spec.params.get(index))
        .map(|p| p.id);
    json!({ "type": "learn", "waiting": waiting, "map": map }).to_string()
}

/// Linking as the page shows it: this instance's number, the group
/// of each of its linked settings by id, and every other instance
/// with the group of each of its settings by key. Numbers this large
/// go as text, since a page's numbers cannot hold them all.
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
                "keys": keys,
            })
        })
        .collect();
    json!({
        "type": "links",
        "me": links.uid().to_string(),
        "groups": groups,
        "peers": peers,
    })
    .to_string()
}

/// A sample is sent as a whole number of this many to full scale: it
/// is shorter to write than a fraction, and fine enough to draw.
pub const SIGNAL_SCALE: f32 = 16384.0;

/// The sound itself: the latest samples that came in and went out,
/// oldest first, at `rate`, each mixed to one channel, and `side`,
/// half of what the left going out has that the right has not: the
/// left is `output + side` and the right `output - side`. `at` is how
/// many samples of sound have ever gone by, so the page can tell
/// which of these are new since the last it was sent. `alike` is how
/// alike the left and the right are as the plugin measured it from
/// every sample (`Scope::alike`), where it has two channels out, and
/// `spread`, when it is given, how much of each step of pitch is on
/// the sides (`spread::Spread`). `followed`, when it is given, is how
/// loud what a plugin with a sidechain follows is at each of the
/// same steps, in dB (`Spread::levels`).
#[allow(clippy::too_many_arguments)]
pub fn signal(
    rate: f32,
    at: u64,
    input: &[f32],
    output: &[f32],
    apart: &[f32],
    alike: Option<f32>,
    spread: Option<&[i32]>,
    followed: Option<&[i32]>,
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
    });
    if let Some(alike) = alike {
        // To a thousandth: finer than it is read.
        told["alike"] = json!((alike as f64 * 1000.0).round() / 1000.0);
    }
    if let Some(spread) = spread {
        told["spread"] = json!(spread);
    }
    if let Some(followed) = followed {
        told["followed"] = json!(followed);
    }
    told.to_string()
}

/// The kit's own page, the same for every plugin.
const KIT: [kit::Asset; 5] = [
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
    ("/kit/kit.css", "text/css", include_str!("../../ui/kit.css")),
    (
        "/kit/kit.js",
        "text/javascript",
        include_str!("../../ui/kit.js"),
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
        meters: &[meter(2, "out", "Output")],
        assets: &[("/main.js", "text/javascript", "export default 1")],
        themes: &[],
        key_in: 0,
        keys: 0,
        category: kit::Category::Other,
        reopened: |_, _| {},
    };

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
        let meters: Value = serde_json::from_str(&meters(&SPEC, &[0.0])).expect("json");

        assert_eq!(state["texts"], json!(["0 ms", "Tape"]));
        assert_eq!(meters["levelTexts"], json!(["silent"]));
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
            ("/kit/look.css", Some("text/css")),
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
}
