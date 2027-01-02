//! What Learn promises here, held to by the kit's own checks.

use kit_ceiling::KitCeiling;
use kit_test::learn;

#[test]
fn what_is_found_is_at_the_mark_and_sets_only_what_it_has() {
    learn::finds_the_mark::<KitCeiling>(&["gains", "link_strikes", "link_sides", "auto_release"]);
}

#[test]
fn it_learns_from_what_plays_and_moves_nothing_by_itself() {
    learn::learns_from_what_plays::<KitCeiling>();
}

#[test]
fn a_mark_can_be_taken_from_a_record_that_plays() {
    learn::takes_a_mark_from_a_record::<KitCeiling>();
}
