//! What every plugin is held to. See `kit/test/src/checks.rs`.
//!
//! Brimful may take 15% of a core on average where every other plugin
//! may take 10%, by the owner's word (`docs/decisions/0013`). It is a
//! whole mastering chain and sits at 6% to 8% on a quiet machine, so
//! the noise of a shared one put it over the line on days nothing in
//! it had changed. No block may take over half its own length, as for
//! every plugin.

kit_test::suite!(brimful::Brimful, mean: 0.15);
