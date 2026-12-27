//! The settings of the plugin the tests put in a chain
//! (`examples/held-step.rs`), by their ids. Apart from it, since a test
//! that took in the plugin itself would have two of the entry a host
//! looks for: that one's and Kit Chain's.
#![allow(dead_code)]

pub const DRIVE: u32 = 10;
pub const LATE: u32 = 11;
pub const SLOW: u32 = 12;
pub const KEYED: u32 = 13;
/// What of the song's place it gives in place of a sound, over a
/// thousand: nought for the sound itself.
pub const SAYS: u32 = 14;
pub const LOOP_START: f64 = 1.0;
pub const LOOP_END: f64 = 2.0;
pub const LOOPING: f64 = 3.0;
pub const BAR: f64 = 4.0;
pub const BARS: f64 = 5.0;
