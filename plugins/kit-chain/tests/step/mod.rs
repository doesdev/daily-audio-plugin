//! The settings of the plugin the tests put in a chain
//! (`examples/held-step.rs`), by their ids. Apart from it, since a test
//! that took in the plugin itself would have two of the entry a host
//! looks for: that one's and Kit Chain's.
#![allow(dead_code)]

pub const DRIVE: u32 = 10;
pub const LATE: u32 = 11;
pub const SLOW: u32 = 12;
pub const KEYED: u32 = 13;
