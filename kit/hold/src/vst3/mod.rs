//! A VST3, held.

// The SDK's enums are i32 on Windows and u32 elsewhere, so their casts
// are needed on one platform and not on the other.
#![allow(clippy::unnecessary_cast)]

mod changes;
mod context;
mod editor;
mod held;
mod library;
mod notes;
mod runs;
mod song;
mod state;
mod units;
mod values;

pub use held::Held;
pub use library::{Inside, inner};

use crate::Refused;
use ::vst3::ComRef;
use ::vst3::Steinberg::IPluginFactory;
use ::vst3::Steinberg::Vst::TChar;
use std::ffi::c_void;

/// See `crate::Held::of_factory`.
///
/// # Safety
/// `factory` must be an `IPluginFactory`.
pub unsafe fn of_factory(factory: *mut c_void, class: &str, copy: bool) -> Result<Held, Refused> {
    let factory = unsafe { ComRef::from_raw(factory.cast::<IPluginFactory>()) };
    library::make(factory.ok_or(Refused::NotAPlugin)?, class, copy, false)
}

// Words in a buffer of a set length, as far as their end.
fn wide(from: &[TChar]) -> String {
    let long = from.iter().position(|c| *c == 0).unwrap_or(from.len());
    String::from_utf16_lossy(&from[..long])
}

// The same at an address, whose end is all that says how long it is.
unsafe fn wide_at(from: *const TChar) -> Vec<TChar> {
    if from.is_null() {
        return Vec::new();
    }
    let all = (0..).map(|k| unsafe { *from.add(k) });
    all.take_while(|c| *c != 0).collect()
}

// How much of `text` goes in `room` with its end, cut between letters.
fn fits(text: &[TChar], room: usize) -> usize {
    let long = text.len().min(room.saturating_sub(1));
    let halved = long < text.len() && long > 0 && (0xD800..0xDC00).contains(&text[long - 1]);
    long - usize::from(halved)
}

fn write(text: &str, into: &mut [TChar]) {
    let text: Vec<TChar> = text.encode_utf16().collect();
    let long = fits(&text, into.len());
    into[..long].copy_from_slice(&text[..long]);
    if let Some(end) = into.get_mut(long) {
        *end = 0;
    }
}
