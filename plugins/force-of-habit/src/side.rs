//! Force of Habit's side off the audio thread: it has the latest
//! picture of the round for the page when the page asks, and keeps
//! what was learned with the project while Keep is on.

use kit::{Built, Hand, Parts, Side};
use kit_dsp::{CELLS, COLUMNS, FLOOR_DB, HITS};
use std::fmt::Write;

/// The name what was learned is kept under.
pub const PART: &str = "habit";
// The first byte of each message `process` sends back.
const PICTURE: u8 = 0;
const LEARNED: u8 = 1;

/// A picture as `process` sends it: the kind, how many rounds are
/// learned, how it stands (0 at work, 1 with the song stopped, 2 with
/// what is kept waiting for its own round), the beats in a round, each
/// column's usual level, level now and gain, and the hits there usually
/// are: how many, then where each is in the round and how late it was
/// the last time it came, in halves of a millisecond.
pub const PICTURE_BYTES: usize = 4 + COLUMNS * 3 + 1 + HITS * 3;
// A hit nothing can be said of yet.
const UNSAID: i8 = i8::MIN;
/// What was learned, as it is sent and kept: the kind, the length of
/// its round in quarter notes, and a byte a cell.
pub const LEARNED_BYTES: usize = 5 + CELLS;

/// What was learned, as it was last kept.
pub struct Saved {
    pub beats: f64,
    pub cells: Box<[u8]>,
}

// A level as a byte, half a decibel a step from 1, and nought for
// none.
fn level_byte(db: Option<f32>) -> u8 {
    db.map_or(0, |db| {
        ((db - FLOOR_DB) * 2.0 + 1.0).clamp(1.0, 255.0) as u8
    })
}

fn byte_level(byte: u8) -> Option<f32> {
    (byte > 0).then(|| (byte as f32 - 1.0) / 2.0 + FLOOR_DB)
}

/// Puts a picture in `into`: `column` gives a column's usual level,
/// its level this time round and its gain, in dB, and `hits` where in
/// the round each usual hit is and how late it was, in milliseconds.
pub fn write_picture(
    into: &mut [u8; PICTURE_BYTES],
    rounds: u8,
    stands: u8,
    beats: u8,
    column: impl Fn(usize) -> (Option<f32>, f32, f32),
    hits: impl Iterator<Item = (f64, Option<f32>)>,
) {
    into[..4].copy_from_slice(&[PICTURE, rounds, stands, beats]);
    for k in 0..COLUMNS {
        let (usual, now, gain) = column(k);
        let at = 4 + k * 3;
        into[at] = level_byte(usual);
        into[at + 1] = level_byte(Some(now));
        into[at + 2] = (gain * 5.0 + 128.0).round().clamp(0.0, 255.0) as u8;
    }
    let (many, places) = into[4 + COLUMNS * 3..].split_at_mut(1);
    many[0] = 0;
    for ((at, late), said) in hits.zip(places.as_chunks_mut::<3>().0) {
        let place = ((at * 65_535.0) as u16).to_le_bytes();
        let late = late.map_or(UNSAID, |ms| (ms * 2.0).round().clamp(-127.0, 127.0) as i8);
        *said = [place[0], place[1], late as u8];
        many[0] += 1;
    }
}

/// The picture as the page is told it, or nothing for another message.
pub fn picture_json(bytes: &[u8]) -> Option<String> {
    if bytes.len() != PICTURE_BYTES || bytes[0] != PICTURE {
        return None;
    }
    let mut json = format!(
        r#"{{"rounds":{},"stopped":{},"waiting":{},"beats":{},"columns":["#,
        bytes[1],
        bytes[2] == 1,
        bytes[2] == 2,
        bytes[3]
    );
    let (columns, hits) = bytes[4..].split_at(COLUMNS * 3);
    for (k, at) in columns.as_chunks::<3>().0.iter().enumerate() {
        let comma = if k > 0 { "," } else { "" };
        let gain = (at[2] as f32 - 128.0) / 5.0;
        let now = byte_level(at[1]).unwrap_or(FLOOR_DB);
        // Writing to a string cannot fail.
        let _ = match byte_level(at[0]) {
            Some(usual) => write!(json, "{comma}[{usual},{now},{gain}]"),
            None => write!(json, "{comma}[null,{now},{gain}]"),
        };
    }
    json.push_str(r#"],"hits":["#);
    let (many, places) = (hits[0] as usize, hits[1..].as_chunks::<3>().0);
    for (k, [low, high, late]) in places.iter().take(many).enumerate() {
        let comma = if k > 0 { "," } else { "" };
        let at = u16::from_le_bytes([*low, *high]) as f32 / 65_535.0;
        let _ = match *late as i8 {
            UNSAID => write!(json, "{comma}[{at:.4},null]"),
            late => write!(json, "{comma}[{at:.4},{}]", late as f32 / 2.0),
        };
    }
    json.push_str("]}");
    Some(json)
}

/// Puts the start of what was learned in `into`, and gives back where
/// its cells go.
pub fn learned_in(into: &mut [u8; LEARNED_BYTES], beats: f64) -> &mut [u8] {
    into[0] = LEARNED;
    into[1..5].copy_from_slice(&(beats as f32).to_le_bytes());
    &mut into[5..]
}

/// What `process` reads of the kept parts.
pub fn built(parts: &Parts) -> Option<Built> {
    let bytes = parts.get(PART)?;
    let (beats, cells) = bytes.split_first_chunk::<4>()?;
    let beats = f32::from_le_bytes(*beats) as f64;
    if cells.len() != CELLS || !beats.is_finite() || beats <= 0.0 {
        return None;
    }
    Some(Box::new(Saved {
        beats,
        cells: cells.into(),
    }))
}

#[derive(Default)]
pub struct Desk {
    picture: Option<String>,
}

impl Side for Desk {
    // The page asks for a picture when it can draw one, so none waits
    // for an editor that is shut.
    fn hear(&mut self, _message: &str, hand: &Hand) {
        if let Some(picture) = self.picture.take() {
            hand.say(&picture);
        }
    }

    fn heard(&mut self, bytes: &[u8], hand: &Hand) {
        match bytes.first() {
            Some(&PICTURE) => self.picture = picture_json(bytes),
            Some(&LEARNED) if bytes.len() == LEARNED_BYTES => {
                let learned = &bytes[1..];
                if hand.keep().get(PART).as_deref() != Some(learned) {
                    hand.keep().put(PART, learned);
                }
            }
            _ => {}
        }
    }
}
