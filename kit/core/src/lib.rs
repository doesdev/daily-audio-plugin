//! What every plugin in this repo is made of: a spec (who it is, its
//! parameters and meters), saved state, and one `process` call. The
//! format crates (`kit-vst3`, `kit-clap`) turn a `Plugin` into something
//! a host loads; nothing here knows about a host.

/// The brand every plugin here ships under: Daily Audio Plugin, DAP
/// for short. `VENDOR` is what a host shows as the maker.
pub const VENDOR: &str = "Daily Audio Plugin";
pub const BRAND: &str = "DAP";
/// The folder a person's presets and the editor's own data are kept
/// under. It is the name the first plugins shipped with and stays so:
/// renaming it would strand what people have already saved there.
pub const HOME: &str = "doesdev";

pub mod defaults;
pub mod denormal;
mod learn;
pub mod level;
pub mod link;
mod param;
mod plugin;
mod runner;
mod scope;
mod shared;
pub mod state;

pub use learn::{LEARNABLE, Learn};
pub use link::{Links, Peer};
pub use param::{
    BAND_SETTINGS, BANDS, BYPASS, KEY_FROM, KEY_HEAR, KEY_OF, KEY_TO, Kind, MATCH, MIX, Param,
    Quality, Rate, SIDES_FROM, balance, band_border, band_count, band_mix, bypass, input_level,
    iron_drive, iron_grip, iron_material, iron_ring, iron_size, iron_source, iron_top, key,
    key_from, key_half, key_hear, key_of, key_to, level_link, level_match, list, listen, meter,
    mix, output_level, oversampling, quality, range, render_quality, sides_from, toggle, tube_bias,
    tube_bloom, tube_feedback, tube_glow, tube_grid, tube_sag, tube_stage,
};
pub use plugin::{Asset, Category, Info, OPENS_AT, Plugin, Role, Spec, opens_at};
pub use runner::{Block, EVENTS, Event, Runner, Sample, Transport, source};
pub use scope::{LONG, SCOPE, Scope};
pub use shared::{BEGIN, END, SET, Shared};
