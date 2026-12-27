//! Understudy's side off the audio thread: it has the latest picture
//! of the round for the page when the page asks.

use kit::{Hand, Side};
use kit_dsp::{COLUMNS, FLOOR_DB};
use std::fmt::Write;

/// A picture as `process` sends it: how many rounds are learned where
/// the song is, whether it is stopped, the beats in a round, and each
/// column's usual level, its level this time and how loud the
/// stand-in played there, if it did.
pub const PICTURE_BYTES: usize = 3 + COLUMNS * 3;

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
/// its level this time round and the stand-in's, in dB.
pub fn write_picture(
    into: &mut [u8; PICTURE_BYTES],
    rounds: u8,
    stopped: bool,
    beats: u8,
    column: impl Fn(usize) -> (Option<f32>, f32, Option<f32>),
) {
    into[..3].copy_from_slice(&[rounds, stopped as u8, beats]);
    for k in 0..COLUMNS {
        let (usual, now, stood) = column(k);
        let at = 3 + k * 3;
        into[at] = level_byte(usual);
        into[at + 1] = level_byte(Some(now));
        into[at + 2] = level_byte(stood);
    }
}

/// The picture as the page is told it, or nothing for another message.
pub fn picture_json(bytes: &[u8]) -> Option<String> {
    if bytes.len() != PICTURE_BYTES {
        return None;
    }
    let mut json = format!(
        r#"{{"rounds":{},"stopped":{},"beats":{},"columns":["#,
        bytes[0],
        bytes[1] == 1,
        bytes[2]
    );
    for (k, at) in bytes[3..].as_chunks::<3>().0.iter().enumerate() {
        let comma = if k > 0 { "," } else { "" };
        let now = byte_level(at[1]).unwrap_or(FLOOR_DB);
        let or_null = |level: Option<f32>| level.map_or("null".to_string(), |l| l.to_string());
        // Writing to a string cannot fail.
        let _ = write!(
            json,
            "{comma}[{},{now},{}]",
            or_null(byte_level(at[0])),
            or_null(byte_level(at[2]))
        );
    }
    json.push_str("]}");
    Some(json)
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

    fn heard(&mut self, bytes: &[u8], _hand: &Hand) {
        if let Some(picture) = picture_json(bytes) {
            self.picture = Some(picture);
        }
    }
}
