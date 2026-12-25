//! A capture run again: the sound that went into a plugin when Kit
//! Introspect kept it, through that plugin as it is built today, held
//! against the sound that came out then (`docs/captures.md`).
//!
//! `npm run captures -- replay` is how it is asked for. It runs the
//! suite's `a_capture_run_again`, which does nothing unasked.

use kit::{Keep, Plugin, Runner, Shared, Spec, Transport, state};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

/// Where the folder of the capture is said.
pub const CAPTURE: &str = "DAP_CAPTURE";

const BLOCK: usize = 128;

/// How quiet is taken for nothing, in dB.
const NOTHING: f64 = -200.0;

/// What came of running one again.
#[derive(Debug, Clone, PartialEq)]
pub struct Again {
    pub rate: u32,
    /// How far what comes out now is from what came out then, in dB
    /// under what came out then, a second to each. `None` where the two
    /// are the same to the bit.
    pub off_db: Vec<Option<f64>>,
    /// How much louder it is now over all of it, in dB.
    pub louder_db: f64,
    /// Settings whose moves were played again, and moves that could not
    /// be placed.
    pub moved: usize,
    pub unplaced: usize,
    /// Whether it listens to a sidechain, which a capture has not got.
    pub keyed: bool,
    /// What comes out now.
    pub now: Vec<Vec<f32>>,
}

impl Again {
    pub fn said(&self) -> Value {
        json!({
            "rate": self.rate,
            "off_db": self.off_db.iter()
                .map(|off| off.map(|db| (db * 10.0).round() / 10.0))
                .collect::<Vec<_>>(),
            "louder_db": (self.louder_db * 100.0).round() / 100.0,
            "moved": self.moved,
            "unplaced": self.unplaced,
            "keyed": self.keyed,
        })
    }
}

fn power(sound: &[&[f32]]) -> f64 {
    sound
        .iter()
        .flat_map(|ch| ch.iter())
        .map(|x| (*x as f64).powi(2))
        .sum()
}

fn db(power: f64) -> f64 {
    (10.0 * power.max(1e-300).log10()).max(NOTHING)
}

// One setting moved while the sound that was kept was playing.
struct Move {
    frame: usize,
    index: usize,
    to: f64,
}

// The moves of the plugin itself in the order they were made, those
// that cannot be placed, and `values` put back to what they were before
// the first of them.
fn moves(spec: &Spec, said: &Value, values: &mut [f64]) -> (Vec<Move>, usize) {
    let mut unplaced = 0;
    let all = said["moves"].as_array().cloned().unwrap_or_default();
    let mut placed: Vec<(Move, f64)> = Vec::new();
    for one in &all {
        let index = spec.params.iter().position(|param| one["key"] == param.key);
        let ours = one["uid"].is_null() || one["uid"] == said["what"]["uid"];
        let (Some(index), true) = (index, ours) else {
            continue;
        };
        match (
            one["frame"].as_u64(),
            one["from"].as_f64(),
            one["to"].as_f64(),
        ) {
            (Some(frame), Some(from), Some(to)) => placed.push((
                Move {
                    frame: frame as usize,
                    index,
                    to,
                },
                from,
            )),
            _ => unplaced += 1,
        }
    }
    placed.sort_by_key(|(one, _)| one.frame);
    // A move is written down to five places; where it came to rest is
    // in the state, whole.
    for (one, from) in placed.iter_mut().rev() {
        one.to = values[one.index];
        values[one.index] = *from;
    }
    (placed.into_iter().map(|(one, _)| one).collect(), unplaced)
}

/// Runs the capture in `dir` through `P` again. What is wrong with the
/// capture, where it cannot be.
pub fn run<P: Plugin>(dir: &Path) -> Result<Again, String> {
    let text = std::fs::read_to_string(dir.join("capture.json"))
        .map_err(|ex| format!("capture.json could not be read: {ex}"))?;
    let said: Value = serde_json::from_str(&text).map_err(|ex| format!("capture.json: {ex}"))?;
    let of = said["what"]["clap_id"].as_str().unwrap_or("");
    if of != P::INFO.clap_id {
        return Err(format!("it is of {of}, and this is {}", P::INFO.clap_id));
    }
    if said["chain"]["whole"] == true {
        return Err("it is of a whole chain, and a plugin is run again by itself".into());
    }
    let sound = |file: &str| {
        kit_probe::wav::read(&dir.join(file))
            .map_err(|ex| format!("{file} could not be read: {ex}"))
    };
    let ((rate, before), (_, after)) = (sound("before.wav")?, sound("after.wav")?);
    let file = said["what"]["state"]
        .as_str()
        .filter(|name| !name.contains(['/', '\\']))
        .ok_or("it has no saved state")?;
    let bytes = std::fs::read(dir.join(file)).map_err(|ex| format!("{file}: {ex}"))?;
    let spec = Spec::of::<P>();
    let loaded = state::load(&spec, P::adopt, &bytes).ok_or("its state is not one of this")?;

    let shared = Arc::new(Shared::new(&spec));
    let keep = Arc::new(Keep::of::<P>());
    state::take(&shared, &keep, loaded);
    let mut runner = Runner::<P>::new(rate as f32, BLOCK);
    runner.keep(keep);
    shared.snapshot(&mut runner.params);
    let (moves, unplaced) = moves(&spec, &said, &mut runner.params);
    runner.settle();

    // What went in was kept as late as the plugin is, so the two lie
    // one on the other: it is given the sound that much further on.
    let late = runner.latency() as usize;
    let frames = before.first().map_or(0, Vec::len);
    let total = frames + late;
    let takes = P::INFO.audio_in as usize;
    let mut now = vec![vec![0.0f32; frames]; P::INFO.audio_out as usize];
    let mut left = moves.iter().peekable();
    let mut at = 0;
    while at < total {
        // A move is placed by what was coming out as it was made.
        while let Some(one) = left.next_if(|one| one.frame + late <= at) {
            runner.params[one.index] = one.to;
        }
        let next = left
            .peek()
            .map_or(total, |one| (one.frame + late).min(total));
        let n = (next - at).clamp(1, BLOCK).min(total - at);
        let transport = Transport {
            playing: true,
            sample: Some(at as i64),
            ..Transport::default()
        };
        runner.run(
            n,
            transport,
            |ch, start, into| {
                let from = before.get(ch).filter(|_| ch < takes);
                for (i, x) in into.iter_mut().enumerate() {
                    *x = from
                        .and_then(|from| from.get(at + start + i))
                        .copied()
                        .unwrap_or(0.0);
                }
            },
            |ch, start, from| {
                for (i, x) in from.iter().enumerate() {
                    if let Some(to) = (at + start + i).checked_sub(late) {
                        now[ch][to] = *x;
                    }
                }
            },
            |_| {},
        );
        at += n;
    }

    // What came out last was made of sound that is not in it.
    let frames = frames.saturating_sub(late);
    now.iter_mut().for_each(|ch| ch.truncate(frames));
    let after: Vec<&[f32]> = after.iter().map(|ch| &ch[..frames.min(ch.len())]).collect();
    let pairs: Vec<(&[f32], &[f32])> = after
        .iter()
        .copied()
        .zip(now.iter().map(Vec::as_slice))
        .collect();
    let off_db = (0..frames)
        .step_by(rate.max(1) as usize)
        .map(|from| {
            let to = (from + rate as usize).min(frames);
            if pairs
                .iter()
                .all(|(then, now)| then[from..to] == now[from..to])
            {
                return None;
            }
            let apart: f64 = pairs
                .iter()
                .flat_map(|(then, now)| then[from..to].iter().zip(&now[from..to]))
                .map(|(then, now)| (*then as f64 - *now as f64).powi(2))
                .sum();
            let then: Vec<&[f32]> = pairs.iter().map(|(then, _)| &then[from..to]).collect();
            Some(db(apart) - db(power(&then)))
        })
        .collect();
    let all = |sound: Vec<&[f32]>| db(power(&sound));
    let louder_db = all(pairs.iter().map(|(_, now)| &now[..]).collect())
        - all(pairs.iter().map(|(then, _)| &then[..]).collect());
    Ok(Again {
        rate,
        off_db,
        louder_db,
        moved: moves.len(),
        unplaced,
        keyed: P::KEY_IN > 0,
        now,
    })
}

/// Runs the capture `DAP_CAPTURE` names and prints what came of it, a
/// line for a program, with what comes out now beside the rest of it as
/// `now.wav`. Nothing where none is named.
pub fn asked<P: Plugin>() {
    let Some(dir) = std::env::var_os(CAPTURE).filter(|dir| !dir.is_empty()) else {
        return;
    };
    let dir = Path::new(&dir);
    let said = match run::<P>(dir) {
        Ok(again) => {
            kit_probe::wav::write(&dir.join("now.wav"), again.rate, &again.now)
                .expect("now.wav could not be written");
            again.said()
        }
        Err(why) => json!({ "trouble": why }),
    };
    println!("again: {said}");
}
