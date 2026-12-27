//! What was read, as the page and a capture are both told of it.

use crate::found::Found;
use crate::moves::Moved;
use crate::trials::{Level, Readings};
use kit::look::{About, Look};
use kit_probe::chain::{Chain, End, Ours, Step};
use kit_probe::{Curve, Scanned, Swept};
use serde_json::{Value, json};

/// Numbers to so many places: a page needs no more, and a capture is
/// read by people too.
pub fn to(places: i32, x: f64) -> Value {
    let by = 10f64.powi(places);
    match x.is_finite() {
        true => json!((x * by).round() / by),
        false => Value::Null,
    }
}

pub fn all(places: i32, of: impl IntoIterator<Item = f32>) -> Value {
    of.into_iter().map(|x| to(places, x as f64)).collect()
}

fn line(places: i32, of: &[f32]) -> Value {
    all(places, of.iter().copied())
}

pub fn curve(curve: &Curve) -> Value {
    json!({
        "gain": line(2, &curve.gain_db),
        "phase": line(0, &curve.phase),
        "sure": line(2, &curve.sure),
        "before": line(1, &curve.before_db),
        "after": line(1, &curve.after_db),
        "added": line(1, &curve.added_db),
    })
}

fn swept(swept: &Swept) -> Value {
    json!({
        "gain": line(2, &swept.gain_db),
        "phase": line(1, &swept.phase),
        "delay_ms": line(3, &swept.delay_ms),
        "harmonics": swept.harmonics_db.iter().map(|h| line(1, h)).collect::<Vec<_>>(),
        "late": to(2, swept.late),
        "upside_down": swept.upside_down,
    })
}

pub fn readings(test: &Readings) -> Value {
    json!({
        "rate": test.rate,
        "level_db": test.level_db,
        "aloud": test.aloud,
        "said_late": test.said_late,
        "swept": test.swept.as_ref().map(|both| both.iter().map(swept).collect::<Vec<_>>()),
        "rendered": test.rendered.map(|(by, at)| json!({
            "most_db": to(2, by as f64), "hz": to(0, at),
        })),
        "tones": test.tones.iter().map(|tone| json!({
            "hz": to(1, tone.hz),
            "gain_db": to(2, tone.gain_db),
            "harmonics_db": to(1, tone.harmonics_db),
            "folded_db": to(1, tone.folded_db),
            "folded_heard_db": to(1, tone.folded_heard_db),
            "rest_db": to(1, tone.rest_db),
            "standing": tone.standing,
        })).collect::<Vec<_>>(),
        "shapes": test.shapes.iter().map(|shape| json!({
            "hz": to(1, shape.hz),
            "amp": to(6, shape.amp),
            "turned": to(1, shape.turned),
            // As a share of how high the sine that went in was.
            "out": all(4, shape.out.iter().map(|x| x / shape.amp as f32)),
        })).collect::<Vec<_>>(),
        "pair_db": test.pair.as_ref().map(|pair| to(1, pair.moved_db)),
        "pair": test.pair.as_ref().map(|pair| json!({
            "low_hz": to(1, pair.low_hz),
            "high_hz": to(1, pair.high_hz),
            "sides": line(1, &pair.sides_db),
            "heard": line(0, &pair.heard_db),
        })),
        "powers": test.swept.as_ref().map(|[left, _]| {
            left.powers_db.iter().map(|p| line(1, p)).collect::<Vec<_>>()
        }),
        "steps": test.steps.iter()
            .map(|step| json!([to(1, step.in_db), to(2, step.out_db)]))
            .collect::<Vec<_>>(),
        "burst": test.burst.as_ref().map(|burst| json!({
            // A thousandth of a second to each.
            "gain": line(2, &burst.gain_db),
            "moved_db": to(2, burst.moved_db),
            "attack_ms": burst.attack_ms.map(|ms| to(2, ms)),
            "release_ms": burst.release_ms.map(|ms| to(1, ms)),
        })),
        "hush": test.hush.as_ref().map(|both| both.iter().map(|hush| json!({
            "level_db": to(1, hush.level_db),
            "peak_db": to(1, hush.peak_db),
            "standing": hush.standing,
        })).collect::<Vec<_>>()),
        "blocks": test.blocks.iter()
            .map(|(size, share)| json!([size, to(5, *share)]))
            .collect::<Vec<_>>(),
        "blocks_apart_db": test.blocks_apart_db.map(|db| to(1, db)),
        "fan": test.fan.as_ref().map(|fan| json!({
            "row": fan.row,
            "lines": fan.lines.iter()
                .map(|(at, gain)| json!({ "at": at, "gain": line(2, gain) }))
                .collect::<Vec<_>>(),
        })),
    })
}

/// What only the longest tests tell.
pub fn map(map: &[Level]) -> Value {
    map.iter()
        .map(|level| {
            json!({
                "level_db": level.level_db,
                "harmonics": level.harmonics_db.iter().map(|h| line(0, h)).collect::<Vec<_>>(),
            })
        })
        .collect()
}

pub fn scan(scan: &[Scanned]) -> Value {
    scan.iter()
        .map(|note| {
            json!({
                "hz": to(1, note.hz),
                "out": line(0, &note.out_db),
                "folded": note.folded.iter()
                    .map(|(row, db)| json!([row, to(0, *db as f64)]))
                    .collect::<Vec<_>>(),
                "folded_heard_db": to(1, note.folded_heard_db),
            })
        })
        .collect()
}

pub fn found(all: &[Found]) -> Value {
    all.iter()
        .map(|one| json!({ "kind": one.kind, "wrong": one.wrong, "said": one.said }))
        .collect()
}

pub fn moved(moved: &Moved) -> Value {
    json!({
        "uid": moved.uid.to_string(),
        "who": moved.who,
        "key": moved.key,
        "title": moved.title,
        "from": to(5, moved.from),
        "to": to(5, moved.to),
        "from_text": moved.from_said,
        "to_text": moved.to_said,
        "ago_ms": moved.when.elapsed().as_millis() as u64,
        "did": moved.did.as_ref().map(|did| json!({
            "said": did.said(),
            "louder_db": to(2, did.louder_db),
            "most_db": to(2, did.most_db as f64),
            "most_hz": to(0, did.most_hz),
            "dirt_db": did.dirt_db.map(|db| to(1, db)),
        })),
    })
}

pub fn ours(ours: &Ours) -> Value {
    let mut said = ours.write();
    said["label"] = json!(ours.label());
    said
}

/// Its settings, each in the words its own editor uses.
pub fn settings(about: &About, look: &Look) -> Value {
    about
        .rows
        .iter()
        .zip(look.values())
        .enumerate()
        .filter(|(_, (row, _))| !row.meter)
        .map(|(i, (row, norm))| {
            let plain = row.plain(norm);
            json!({
                "row": i,
                "key": row.key,
                "title": row.title,
                "group": row.group,
                "text": row.text(norm),
                "plain": plain,
                "norm": norm,
                "moved": (plain - row.default).abs() > 1e-6 * row.default.abs().max(1.0),
                "own": i < about.own,
            })
        })
        .collect()
}

/// Who it is and how it stands, for a capture.
pub fn about(about: &About, look: &Look, label: &str) -> Value {
    let rate = look.rate() as f64;
    json!({
        "label": label,
        "plugin": about.named.plugin,
        "version": about.version,
        // Only of one that is not ours.
        "maker": (!about.maker.is_empty()).then_some(&about.maker),
        "clap_id": about.clap_id,
        "track": about.named.track,
        "called": about.named.name,
        "id": about.id.to_string(),
        "inputs": about.inputs,
        "outputs": about.outputs,
        "said_late": look.late(),
        "rate": rate,
        "rendering": look.rendering(),
        "settings_in_all": about.in_all,
        "settings": settings(about, look),
    })
}

/// A step that is not one of ours, as a person put it.
pub fn step(step: &Step) -> Value {
    let mut said = step.write();
    said["label"] = json!(step.label());
    if let Step::Other(other) = step {
        said["settings"] = other
            .set()
            .iter()
            .map(|(name, value)| json!({ "title": name, "text": value }))
            .collect();
    }
    said
}

/// Where a chain ends, in words.
pub fn end(chain: &Chain, by_a_sender: bool) -> String {
    match chain.ends(by_a_sender) {
        End::Here => "here".into(),
        End::Itself => "its own way out".into(),
        End::Ours(ours) => ours.label(),
    }
}
