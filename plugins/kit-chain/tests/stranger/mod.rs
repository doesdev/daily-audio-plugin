//! What the tests know of the plugin that says nothing of being ours
//! (`examples/held-stranger.rs`), apart from it for the same reason as
//! the other (`step`).
#![allow(dead_code)]

pub const DRIVE: u32 = 40;
pub const SHAPE: u32 = 41;
pub const BENT: &str = "Bent";
pub const LATE: usize = 64;

/// What it makes of a sound.
pub fn made(x: f32, drive: f32) -> f32 {
    match drive > 0.0 {
        true => (x * drive).tanh() / drive.tanh(),
        false => x * 2.0,
    }
}
