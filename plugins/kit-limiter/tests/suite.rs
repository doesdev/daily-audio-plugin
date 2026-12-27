//! What every plugin is held to. See `kit/test/src/checks.rs`.
//!
//! Kit Limiter may take 15% of a core on average, as Brimful may and by
//! the owner's word (`docs/decisions/0013`): it is Brimful's bands and
//! ceiling, and sits where Brimful does. No block may take over half
//! its own length, as for every plugin.

kit_test::suite!(kit_limiter::KitLimiter, mean: 0.15);
