//! Elbow Room's side off the audio thread: it keeps the latest
//! partials the ear found, for the page when the page asks.

use kit::{Hand, Side};
use kit_dsp::MOST_PARTIALS;
use std::fmt::Write;

/// A picture as `process` sends it: how many partials, then each one's
/// pitch in quarters of a hertz (two bytes) and level in half decibels
/// over -120 dB (one byte).
pub const PICTURE_BYTES: usize = 1 + MOST_PARTIALS * 3;

// The quietest level a picture holds, in dB.
const FLOOR_DB: f64 = -120.0;

/// Puts `partials`, each a pitch in Hz and an amplitude, in `into`.
pub fn write_picture(into: &mut [u8; PICTURE_BYTES], partials: &[(f64, f64)]) {
    let count = partials.len().min(MOST_PARTIALS);
    into.fill(0);
    into[0] = count as u8;
    for (k, &(hz, amp)) in partials.iter().take(count).enumerate() {
        let at = 1 + k * 3;
        let quarters = (hz * 4.0).round().clamp(0.0, u16::MAX as f64) as u16;
        into[at..at + 2].copy_from_slice(&quarters.to_le_bytes());
        let db = 20.0 * amp.max(1e-12).log10();
        into[at + 2] = ((db - FLOOR_DB) * 2.0).round().clamp(0.0, 255.0) as u8;
    }
}

/// The picture as the page is told it, `{"partials":[[hz,db],...]}`,
/// or nothing for bytes that are not one.
pub fn picture_json(bytes: &[u8]) -> Option<String> {
    let count = *bytes.first()? as usize;
    if bytes.len() != PICTURE_BYTES || count > MOST_PARTIALS {
        return None;
    }
    let mut json = String::from(r#"{"partials":["#);
    for (k, at) in bytes[1..].as_chunks::<3>().0.iter().take(count).enumerate() {
        let hz = u16::from_le_bytes([at[0], at[1]]) as f64 / 4.0;
        let db = at[2] as f64 / 2.0 + FLOOR_DB;
        let comma = if k > 0 { "," } else { "" };
        // Writing to a string cannot fail.
        let _ = write!(json, "{comma}[{hz},{db}]");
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
        if let Some(json) = picture_json(bytes) {
            self.picture = Some(json);
        }
    }
}
