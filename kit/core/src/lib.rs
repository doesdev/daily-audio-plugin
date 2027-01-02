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

pub mod aim;
pub mod beside;
mod board;
#[doc(hidden)]
pub mod built;
mod calls;
pub mod defaults;
pub mod denormal;
mod eq;
pub mod everywhere;
pub mod glance;
mod home;
mod keep;
mod learn;
pub mod leaving;
mod less;
pub mod level;
pub mod link;
pub mod look;
mod loud;
pub mod made;
pub mod others;
mod param;
pub mod past;
mod plugin;
mod recast;
pub mod record;
pub mod round;
mod runner;
mod scope;
pub mod send;
mod shared;
mod side;
pub mod song;
pub mod state;
mod typed;
mod unheard;

pub use board::{Board, Named, SLOTS};
pub use calls::{Call, Called, Calls, Going, Sort};
pub use eq::{
    EQ_AHEAD, EQ_AHEAD_MS, EQ_ANALOG, EQ_ATTACK, EQ_BAND_IDS, EQ_BAND_SETTINGS, EQ_BANDS, EQ_BELOW,
    EQ_BYPASS, EQ_CURVES, EQ_EAR, EQ_EAR_PLACES, EQ_FOLLOWS, EQ_FROM_HZ, EQ_FURTHER, EQ_GAIN,
    EQ_GENTLE, EQ_HZ, EQ_KEYED, EQ_LENGTH, EQ_LENGTHS_MS, EQ_LINEAR_FROM, EQ_LINEAR_PHASE,
    EQ_LONGEST_MS, EQ_MORE, EQ_MOVED_DB, EQ_ON, EQ_PHASE, EQ_PLACE, EQ_PLACES, EQ_Q, EQ_RANGE,
    EQ_REACH, EQ_RELATIVE, EQ_RELEASE, EQ_RENDER_LENGTHS_MS, EQ_RESOLUTION, EQ_RESOLUTIONS,
    EQ_SCALE, EQ_SHAPE, EQ_SHAPES, EQ_SLOPE, EQ_SLOPES, EQ_THRESHOLD, EQ_UNITS, EqSet,
    KEY_BAND_SETTINGS, KEY_BANDS, KEY_IDS, KEY_ROWS, KEY_SIDE, eq_ahead, eq_band, eq_bands,
    eq_curve, eq_curves, eq_ears, eq_find, eq_finds, eq_flat, eq_flats, eq_further, eq_furthers,
    eq_gentle, eq_gentles, eq_hit, eq_hits, eq_latency_ms, eq_lean, eq_leans, eq_length, eq_linear,
    eq_linear_from, eq_linear_from_hz, eq_linears, eq_longest, eq_mixed_length, eq_mixed_ms,
    eq_mores, eq_moved, eq_moves, eq_ms, eq_narrow, eq_narrows, eq_phase, eq_render,
    eq_render_length, eq_render_ms, eq_resolution, eq_scale, eq_spread, eq_spreads, eq_stand,
    eq_stand_key, eq_stand_keys, eq_stands, eq_steep, eq_unit, eq_units, joined,
};
pub use everywhere::Rule;
pub use home::Home;
pub use keep::{Build, Built, Keep, Parts};
pub use kit_dsp::MOST_BANDS;
pub use learn::{LEARNABLE, Learn, Map, PRESSES};
pub use less::{Less, Wants};
pub use link::{Links, Peer, Tied};
pub use loud::{HEARS_DB, hears_db};
pub use param::{
    BAND_SETTINGS, BAND_SPLIT, BAND_SPLIT_ID, BANDS, BYPASS, CEILING_GAINS, FILTERS, HEARD,
    HEARD_OCTAVES, HEARS, HELD_LIGHT, HELD_PRISTINE, HELD_WAYS, KEY_FROM, KEY_HEAR, KEY_OF, KEY_TO,
    Kind, MATCH, MIX, Param, Quality, Rate, SIDES_FROM, SIDES_HIGHER, SIDES_MAKEUP, SIDES_SLOPE,
    SIDES_TAKEN, STRUCK, auto_gain, auto_gain_heard, auto_gain_of, balance, band_border,
    band_count, band_mix, bypass, ceiling, ceiling_ahead, ceiling_auto, ceiling_between,
    ceiling_gains, ceiling_sides, ceiling_strikes, coil_drive, coil_iron, coil_key, coil_on,
    coil_share, coil_size, dither, dither_bits, dither_shape, filters, hears, held_file,
    held_follow, held_playing, held_tones, held_way, input_level, iron_drive, iron_grip,
    iron_material, iron_ring, iron_size, iron_source, iron_top, key, key_from, key_half, key_hear,
    key_of, key_to, learn_aim, level_link, level_match, list, listen, listen_sides, listened,
    meter, mix, name_sum, output_level, oversampling, pan, play_best, polarity, quality, range,
    render_best, render_quality, renders_best, ride, ride_fall, ride_hold, ride_low_to,
    ride_middle_to, ride_pace, ride_push, ride_rise, ride_round, ride_together, sides_by,
    sides_corner, sides_from, sides_further, sides_higher, sides_makeup, sides_out, sides_slope,
    sides_taken, struck, takes_best, toggle, tube_bias, tube_bloom, tube_feedback, tube_glow,
    tube_grid, tube_sag, tube_stage,
};
pub use plugin::{
    Adopted, Asset, Carries, Category, Info, OPENS_AT, Plugin, Role, Spec, mix_by_band, opens_at,
};
pub use record::Record;
pub use runner::{
    Block, EVENTS, Event, Frames, HEARS_CHANGE, HEARS_EAR, HEARS_GUARD, HEARS_IN, HEARS_KEY,
    HEARS_MIX, Runner, Sample, Scale, Transport, source,
};
pub use scope::{
    Around, LONG, Levels, MOST_LEANS, MOST_SAVED, MOST_STEPS, OnLater, Pair, SCOPE, Scope, Steps,
    long_for,
};
pub use shared::{BEGIN, END, SET, Shared};
pub use side::{Ask, Back, Common, Desk, Hand, Main, Others, Reach, Side};
pub use unheard::Unheard;
