//! What would be missed: the chain as it is, played over the last few
//! seconds again with each step left out in turn, and how far that is
//! from the whole.
//!
//! Loudness is told apart from everything else. A step that only makes
//! it louder would be missed by nobody who has a fader, and one that is
//! judged by how loud it is wins whatever it does.

use crate::copies::{self, Bare, as_it_is, made};
use crate::crew::{Crew, Stands};
use crate::layout::{HANDS, Layout};
use crate::side::Shared;
use crate::stage::{Ring, Song, back_for};
use kit::{Event, Main, Transport};
use kit_dsp::Fft;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

const BLOCK: usize = 512;
const LONG: usize = 2048;
const HOP: usize = LONG / 2;
// Three steps of pitch to an octave, about as finely as an ear tells
// one part of a mix from the next.
const COLUMNS: usize = 30;
const LOWEST: f32 = 25.0;
const HIGHEST: f32 = 18_000.0;
// How far under the loudest of a moment a part of it still counts, and
// how quiet a moment is that has nothing in it, both in dB.
const HEARD_DB: f32 = 40.0;
const SILENT_DB: f32 = -70.0;
// How much of the start is only for the plugins to settle.
const SETTLES_SECONDS: f32 = 0.4;

type Stereo = [Vec<f32>; 2];

/// How far one sound is from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apart {
    /// How many dB each pitch that can be heard is out by, on average,
    /// once both are as loud.
    pub by: f32,
    /// How much louder the other is, in dB.
    pub up: f32,
}

fn mean_db(sound: &Stereo) -> f32 {
    let all = sound.iter().flatten();
    let power: f64 = all.map(|x| (*x as f64).powi(2)).sum();
    let count = (sound[0].len() * 2).max(1) as f64;
    10.0 * (power / count).max(1e-15).log10() as f32
}

// The loudness in dB of each step of pitch of each moment, left and
// then right.
fn seen(sound: &Stereo, rate: f32) -> Vec<Vec<f32>> {
    let turn = std::f64::consts::TAU / LONG as f64;
    let window: Vec<f64> = (0..LONG)
        .map(|i| 0.5 - 0.5 * (i as f64 * turn).cos())
        .collect();
    let edge = |k: usize| {
        let hz = LOWEST * (HIGHEST / LOWEST).powf(k as f32 / COLUMNS as f32);
        ((hz / rate * LONG as f32) as usize).min(LONG / 2)
    };
    let fft = Fft::new(LONG);
    let moment = |sound: &[f32]| -> Vec<f32> {
        let mut re: Vec<f64> = sound
            .iter()
            .zip(&window)
            .map(|(x, w)| *x as f64 * w)
            .collect();
        let mut im = vec![0.0; LONG];
        fft.run(&mut re, &mut im, false);
        let column = |k: usize| {
            let (from, to) = (edge(k), edge(k + 1).max(edge(k) + 1));
            let bins = (from..to).map(|bin| re[bin].powi(2) + im[bin].powi(2));
            let power = bins.sum::<f64>() / (LONG as f64 / 4.0).powi(2);
            10.0 * power.max(1e-15).log10() as f32
        };
        (0..COLUMNS).map(column).collect()
    };
    let starts = (0..sound[0].len().saturating_sub(LONG - 1)).step_by(HOP);
    starts
        .map(|at| {
            let both = sound.iter().flat_map(|ch| moment(&ch[at..at + LONG]));
            both.collect()
        })
        .collect()
}

/// How far `other` is from `whole`. `None` where there is nothing to
/// be heard in the whole.
pub fn apart(whole: &Stereo, other: &Stereo, rate: f32) -> Option<Apart> {
    let up = mean_db(other) - mean_db(whole);
    let (mut sum, mut count) = (0.0f64, 0usize);
    for (a, b) in seen(whole, rate).iter().zip(&seen(other, rate)) {
        // What is only in the other counts as much as what is only in
        // the whole.
        let pairs = || a.iter().zip(b).map(|(a, b)| (*a, *b - up));
        let most = pairs().fold(f32::MIN, |most, (a, b)| most.max(a).max(b));
        if most < SILENT_DB {
            continue;
        }
        let floor = most - HEARD_DB;
        for (a, b) in pairs().filter(|(a, b)| a.max(*b) >= floor) {
            sum += (a.max(floor) - b.max(floor)).abs() as f64;
            count += 1;
        }
    }
    (count > 0).then(|| Apart {
        by: (sum / count as f64) as f32,
        up,
    })
}

// The last few seconds of what went into the chain, and its sidechain,
// and what was played to it, each by when after the first sample.
struct Came {
    rate: f32,
    sound: Stereo,
    key: Stereo,
    notes: Vec<Event>,
    hands: [f32; HANDS],
}

fn ready(shared: &Shared) -> Option<(Bare, Came, Layout, Vec<u32>)> {
    let (rate, [input, key]) = shared.crew.with(|crew| crew.lately())??;
    let score = shared.crew.with(|crew| crew.score())??;
    let (shop, mut layout, states) = as_it_is(shared)?;
    let at = shared.post.at();
    let frames = (back_for(rate) - 4 * BLOCK).min(at);
    let read = |ring: &Ring| {
        let mut sound: Stereo = [vec![0.0; frames], vec![0.0; frames]];
        let [l, r] = &mut sound;
        ring.read(at - frames, [l, r]);
        sound
    };
    let came = Came {
        rate,
        sound: read(&input),
        key: read(&key),
        notes: score.between(at - frames, at),
        hands: shared.post.hands(),
    };
    layout.solo = None;
    let copy = made(shop, &layout, &states);
    let (stage, _) = copy.prepare(None, rate, BLOCK, 0, false);
    let plays = |key: &u32| {
        copy.crew
            .with(|crew| crew.stands(*key) == Some(Stands::Plays))
            == Some(true)
    };
    let on = layout.steps().filter(|step| step.wear.on);
    let keys = on.map(|step| step.key).filter(plays).collect();
    let bare = Bare {
        shared: copy,
        stage: Some(stage),
    };
    Some((bare, came, layout, keys))
}

// What comes out once the plugins have settled, or `None` when told to
// stop.
fn played(bare: &mut Bare, came: &Came, stop: &AtomicBool) -> Option<Stereo> {
    let stage = bare.stage.as_mut()?;
    stage.reset();
    let mut out = came.sound.clone();
    let [l, r] = &mut out;
    let [kl, kr] = &came.key;
    let mut notes = came.notes.as_slice();
    for start in (0..l.len()).step_by(BLOCK) {
        if stop.load(Ordering::Acquire) {
            return None;
        }
        let to = (start + BLOCK).min(l.len());
        let song = Song {
            at: Transport {
                playing: true,
                tempo: Some(120.0),
                beats: Some(start as f64 * 2.0 / came.rate as f64),
                sample: Some(start as i64),
                signature: Some((4, 4)),
                ..Transport::default()
            },
            hands: came.hands,
        };
        let sound = [&mut l[start..to], &mut r[start..to]];
        let key = [&kl[start..to], &kr[start..to]];
        let (now, later) = notes.split_at(notes.partition_point(|e| (e.offset as usize) < to));
        let now = now.iter().map(|e| Event {
            offset: e.offset - start as u32,
            data: e.data,
        });
        stage.hear(&now.collect::<Vec<_>>());
        notes = later;
        stage.play(&bare.shared.post, sound, key, &song);
    }
    let skips = (stage.late() + (SETTLES_SECONDS * came.rate) as usize).min(l.len());
    Some(out.map(|ch| ch[skips..].to_vec()))
}

/// What each step is worth, for the page. On a thread of its own.
pub fn told(shared: &Weak<Shared>, main: &Main, stop: &AtomicBool) -> Option<Value> {
    let nothing = |why: &str| json!({ "kind": "missed", "steps": [], "trouble": why });
    let weak = shared.clone();
    let made = main.fetch(stop, move |_| {
        let shared = weak.upgrade()?;
        let never = |crew: &mut Crew| copies::never(crew.layout()).map(|s| s.which.name.clone());
        if let Some(name) = shared.crew.with(never)? {
            return Some(Err(name));
        }
        let made = ready(&shared)?;
        shared.sees_out(made.0.shared.clone());
        Some(Ok(made))
    })??;
    let (mut bare, came, layout, keys) = match made {
        Ok(made) => made,
        Err(name) => {
            return Some(nothing(&format!(
                "It takes a copy of the chain, and you have said that {name} is never to be copied"
            )));
        }
    };
    let whole = played(&mut bare, &came, stop)?;
    // The same again: a plugin that never does the same thing twice is
    // not to have that counted as what it is worth.
    let again = played(&mut bare, &came, stop)?;
    let Some(floor) = apart(&whole, &again, came.rate) else {
        return Some(nothing("Play something first: there is nothing to go by"));
    };
    let mut steps = Vec::new();
    for key in keys {
        let copy: Arc<Shared> = bare.shared.clone();
        let without = layout.resting(key);
        main.fetch(stop, move |_| copy.crew.with(|crew| crew.lay(without)))??;
        let without = played(&mut bare, &came, stop)?;
        let Some(apart) = apart(&whole, &without, came.rate) else {
            continue;
        };
        let tenth = |x: f32| (x * 10.0).round() / 10.0;
        steps.push(json!({
            "step": key,
            "by": tenth((apart.by - floor.by).max(0.0)),
            "up": tenth(apart.up),
        }));
    }
    Some(json!({ "kind": "missed", "steps": steps, "floor": floor.by }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn tones(hz: &[(f32, f32)]) -> Stereo {
        let at = |i: usize, (hz, much): &(f32, f32)| {
            (i as f32 / RATE * hz * std::f32::consts::TAU).sin() * much
        };
        let one: Vec<f32> = (0..48_000)
            .map(|i| hz.iter().map(|tone| at(i, tone)).sum())
            .collect();
        [one.clone(), one]
    }

    #[test]
    fn only_what_changes_the_sound_and_not_how_loud_it_is_is_missed() {
        let whole = tones(&[(200.0, 0.2), (3_000.0, 0.2)]);
        let half = tones(&[(200.0, 0.1), (3_000.0, 0.1)]);
        let dull = tones(&[(200.0, 0.2), (3_000.0, 0.02)]);
        let more = tones(&[(200.0, 0.2), (3_000.0, 0.2), (9_000.0, 0.05)]);
        let by = |other: &Stereo| apart(&whole, other, RATE).unwrap();
        assert_eq!(by(&whole), Apart { by: 0.0, up: 0.0 });
        assert!(by(&half).by < 0.01, "{:?}", by(&half));
        assert!((by(&half).up + 6.02).abs() < 0.05, "{:?}", by(&half));
        assert!(by(&dull).by > 3.0, "{:?}", by(&dull));
        assert!(by(&more).by > 1.0, "{:?}", by(&more));
        assert!(by(&dull).by > by(&more).by);
    }

    #[test]
    fn nothing_is_missed_from_silence() {
        let none = [vec![0.0; 48_000], vec![0.0; 48_000]];
        assert_eq!(apart(&none, &none, RATE), None);
    }
}
