//! What every plugin in this repo is held to. A plugin's
//! `tests/suite.rs` is one line, `kit_test::suite!(Mine);`, and gets a
//! test for each check in `checks`. Its own behaviour it tests itself,
//! with the signals and the WAV writer here.

pub mod again;
pub mod budget;
pub mod checks;
pub mod heard;
pub mod learn;
pub mod scenes;
pub mod session;
pub mod signals;
pub mod wav;
pub mod words;

pub use budget::{Counting, allocations};

/// The checks every plugin must pass, as tests, for plugin `$plugin`.
/// Sets the test binary's allocator to one that counts, so it belongs
/// in a test file of its own.
#[macro_export]
macro_rules! suite {
    ($plugin:ty) => {
        $crate::suite!($plugin, mean: $crate::budget::MEAN_CEILING);
    };
    // For a plugin the owner has given more of a core than a tenth,
    // on average: the share is said here, in the plugin's own suite,
    // beside why.
    ($plugin:ty, mean: $mean:expr) => {
        #[global_allocator]
        static ALLOC: $crate::Counting = $crate::Counting;

        #[test]
        fn spec_is_sound() {
            let _beside = $crate::budget::beside();
            $crate::checks::spec_is_sound::<$plugin>();
        }

        #[test]
        fn output_is_finite() {
            let _beside = $crate::budget::beside();
            $crate::checks::output_is_finite::<$plugin>();
        }

        #[test]
        fn plays_at_any_rate_a_host_may_ask_for() {
            let _beside = $crate::budget::beside();
            $crate::checks::plays_at_any_rate_a_host_may_ask_for::<$plugin>();
        }

        #[test]
        fn settings_at_their_ends_stay_finite() {
            let _beside = $crate::budget::beside();
            $crate::checks::settings_at_their_ends_stay_finite::<$plugin>();
        }

        #[test]
        fn sounds_at_its_defaults() {
            let _beside = $crate::budget::beside();
            $crate::checks::sounds_at_its_defaults::<$plugin>();
        }

        #[test]
        fn runs_on_a_small_stack() {
            let _beside = $crate::budget::beside();
            $crate::checks::runs_on_a_small_stack::<$plugin>();
        }

        #[test]
        fn lives_on_a_small_stack() {
            let _beside = $crate::budget::beside();
            $crate::checks::lives_on_a_small_stack::<$plugin>(env!("CARGO_PKG_NAME"));
        }

        #[test]
        fn is_deterministic() {
            let _beside = $crate::budget::beside();
            $crate::checks::is_deterministic::<$plugin>();
        }

        #[test]
        fn block_size_is_not_heard() {
            let _beside = $crate::budget::beside();
            $crate::checks::block_size_is_not_heard::<$plugin>();
        }

        #[test]
        fn never_allocates() {
            let _beside = $crate::budget::beside();
            $crate::checks::never_allocates::<$plugin>();
        }

        #[test]
        fn is_within_budget() {
            let _beside = $crate::budget::beside();
            $crate::checks::is_within_a_mean_of::<$plugin>($mean);
        }

        #[test]
        fn a_reset_fits_in_a_small_buffer() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_reset_fits_in_a_small_buffer::<$plugin>();
        }

        #[test]
        fn a_tail_costs_no_more_than_the_sound() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_tail_costs_no_more_than_the_sound::<$plugin>();
        }

        #[test]
        fn at_no_mix_it_gives_back_what_it_was_given() {
            let _beside = $crate::budget::beside();
            $crate::checks::at_no_mix_it_gives_back_what_it_was_given::<$plugin>();
        }

        #[test]
        fn turning_one_level_up_and_the_other_down_never_swells() {
            let _beside = $crate::budget::beside();
            $crate::checks::turning_one_level_up_and_the_other_down_never_swells::<$plugin>();
        }

        // Not a check: prints how far over, passing or not.
        #[test]
        #[ignore]
        fn how_far_a_note_swells_as_the_levels_move() {
            let _beside = $crate::budget::beside();
            if std::env::var_os("DAP_MEASURE").is_none() {
                return;
            }
            for (case, db) in $crate::checks::swells::<$plugin>() {
                println!("{} {case}: {db:.2} dB", env!("CARGO_PKG_NAME"));
            }
        }

        #[test]
        fn a_half_heard_alone_is_that_half_alone() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_half_heard_alone_is_that_half_alone::<$plugin>();
        }

        #[test]
        fn rendering_at_its_best_the_guard_turns_no_phase() {
            let _beside = $crate::budget::beside();
            $crate::checks::rendering_at_its_best_the_guard_turns_no_phase::<$plugin>();
        }

        #[test]
        fn played_as_rendered_is_what_a_render_gets() {
            let _beside = $crate::budget::beside();
            $crate::checks::played_as_rendered_is_what_a_render_gets::<$plugin>();
        }

        #[test]
        fn a_render_lies_where_playing_did() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_render_lies_where_playing_did::<$plugin>();
        }

        // Not a check: prints what When playing costs, for the plugin's
        // manual and `docs/performance.md`. It waits to be asked, as the
        // one for the hiss does:
        // `DAP_MEASURE=1 cargo test --release -p NAME what_playing_as -- --ignored --nocapture`
        #[test]
        #[ignore]
        fn what_playing_as_rendered_costs() {
            let _beside = $crate::budget::beside();
            if std::env::var_os("DAP_MEASURE").is_none() {
                return;
            }
            for line in $crate::checks::cost_of_playing_as_rendered::<$plugin>(&[]) {
                println!("{line}");
            }
        }

        #[test]
        fn with_every_band_at_nought_it_gives_back_what_it_was_given() {
            let _beside = $crate::budget::beside();
            $crate::checks::with_every_band_at_nought_it_gives_back_what_it_was_given::<$plugin>();
        }

        #[test]
        fn every_band_alike_is_the_plain_mix() {
            let _beside = $crate::budget::beside();
            $crate::checks::every_band_alike_is_the_plain_mix::<$plugin>();
        }

        #[test]
        fn each_band_has_the_mix_it_was_given() {
            let _beside = $crate::budget::beside();
            $crate::checks::each_band_has_the_mix_it_was_given::<$plugin>();
        }

        #[test]
        fn a_mix_by_band_never_allocates() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_mix_by_band_never_allocates::<$plugin>();
        }

        #[test]
        fn hearing_what_is_followed_plays_it() {
            let _beside = $crate::budget::beside();
            $crate::checks::hearing_what_is_followed_plays_it::<$plugin>();
        }

        #[test]
        fn hearing_one_band_of_what_is_followed_plays_it_alone() {
            let _beside = $crate::budget::beside();
            $crate::checks::hearing_one_band_of_what_is_followed_plays_it_alone::<$plugin>();
        }

        #[test]
        fn only_what_it_is_set_to_follow_works_it() {
            let _beside = $crate::budget::beside();
            $crate::checks::only_what_it_is_set_to_follow_works_it::<$plugin>();
        }

        #[test]
        fn what_it_sends_is_what_it_makes() {
            let _beside = $crate::budget::beside();
            $crate::checks::what_it_sends_is_what_it_makes::<$plugin>();
        }

        #[test]
        fn what_goes_either_side_of_an_equaliser_is_what_it_does() {
            let _beside = $crate::budget::beside();
            $crate::checks::what_goes_either_side_of_an_equaliser_is_what_it_does::<$plugin>();
        }

        #[test]
        fn looked_at_it_is_what_it_was() {
            let _beside = $crate::budget::beside();
            $crate::checks::looked_at_it_is_what_it_was::<$plugin>();
        }

        #[test]
        fn a_sidechain_waited_for_works_it_as_a_routed_one() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_sidechain_waited_for_works_it_as_a_routed_one::<$plugin>();
        }

        #[test]
        fn a_pulse_at_the_tempo_works_it_as_a_routed_one() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_pulse_at_the_tempo_works_it_as_a_routed_one::<$plugin>();
        }

        #[test]
        fn a_sent_sidechain_works_it_as_a_routed_one() {
            let _beside = $crate::budget::beside();
            $crate::checks::a_sent_sidechain_works_it_as_a_routed_one::<$plugin>();
        }

        #[test]
        fn the_guard_keeps_the_bass_in_the_middle() {
            let _beside = $crate::budget::beside();
            $crate::checks::the_guard_keeps_the_bass_in_the_middle::<$plugin>();
        }

        #[test]
        fn the_guard_falls_as_fast_as_it_says() {
            let _beside = $crate::budget::beside();
            $crate::checks::the_guard_falls_as_fast_as_it_says::<$plugin>();
        }

        #[test]
        fn the_guard_gives_back_what_it_takes() {
            let _beside = $crate::budget::beside();
            $crate::checks::the_guard_gives_back_what_it_takes::<$plugin>();
        }

        #[test]
        fn the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to() {
            let _beside = $crate::budget::beside();
            $crate::checks::the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to::<$plugin>();
        }

        #[test]
        fn what_the_guard_takes_can_be_seen() {
            let _beside = $crate::budget::beside();
            $crate::checks::what_the_guard_takes_can_be_seen::<$plugin>();
        }

        #[test]
        fn the_least_delay_is_told_and_the_sound_stays_in_line() {
            let _beside = $crate::budget::beside();
            $crate::checks::the_least_delay_is_told_and_the_sound_stays_in_line::<$plugin>();
        }

        // Not a check: prints how loud the hiss is under a low note,
        // for `docs/quality.md`. It renders at the highest rates there
        // are, which is slow, and CI runs everything ignored for the
        // editor's sake, so it also waits to be asked:
        // `DAP_MEASURE=1 cargo test --release -p NAME how_far_under -- --ignored --nocapture`
        #[test]
        #[ignore]
        fn how_far_under_a_low_note_it_hisses() {
            let _beside = $crate::budget::beside();
            if std::env::var_os("DAP_MEASURE").is_none() {
                return;
            }
            for (rate, rendering) in [(48_000.0, false), (192_000.0, false), (192_000.0, true)] {
                println!(
                    "{rate} Hz, rendering {rendering}: {:.0} dB",
                    $crate::checks::hiss_under_a_low_note::<$plugin>(rate, rendering)
                );
            }
        }

        // Not a check: runs a capture of Kit Introspect's through the
        // plugin as it is now, for `npm run captures -- replay`.
        #[test]
        #[ignore]
        fn a_capture_run_again() {
            let _beside = $crate::budget::beside();
            $crate::again::asked::<$plugin>();
        }

        #[test]
        fn held_from_its_own_file_it_is_what_it_is_run_directly() {
            let _beside = $crate::budget::beside();
            $crate::checks::held_from_its_own_file_it_is_what_it_is_run_directly::<$plugin>(env!(
                "CARGO_PKG_NAME"
            ));
        }

        #[test]
        fn comes_through_what_a_host_asks_of_it() {
            let _beside = $crate::budget::beside();
            $crate::session::run::<$plugin>(None);
        }

        #[test]
        fn loads_in_every_format() {
            let _beside = $crate::budget::beside();
            $crate::checks::loads_in_every_format::<$plugin>();
        }
    };
}
