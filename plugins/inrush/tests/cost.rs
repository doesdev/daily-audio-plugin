//! What a sound brought in costs to play. It is in a file of its own so
//! that nothing else is being tested on the machine while it is timed.

use inrush::{Inrush, OWN, VOICES};
use kit::{Event, Keep, Runner, Transport};
use kit_sound::STARTERS;
use std::sync::Arc;

// Eight keys held, as they are or each with a sound of as many
// overtones as are kept, ringing as long as they can.
fn full(rate: f32, block: usize, own: bool) -> Runner<Inrush> {
    let sound = (STARTERS.iter().map(|one| one.sound()))
        .filter(|sound| sound.body.modes.len() >= 24)
        .max_by(|a, b| a.body.ring_s.total_cmp(&b.body.ring_s))
        .expect("a sound");
    let mut runner = Runner::<Inrush>::new(rate, block);
    runner.params[OWN] = own as u8 as f64;
    let keep = Arc::new(Keep::of::<Inrush>());
    keep.load(sound.parts());
    runner.keep(keep);
    for key in 0..VOICES as u8 {
        let data = [0x90, 36 + 5 * key, 100];
        runner.push(Event { offset: 0, data });
    }
    runner
}

fn timed(rate: f32, block: usize, own: bool) -> kit_test::budget::Cost {
    let quiet = vec![0.0; rate as usize / 2];
    kit_test::budget::cost(
        rate,
        block,
        &quiet,
        || full(rate, block, own),
        |runner, chunk| {
            runner.run(
                chunk.len(),
                Transport::default(),
                |_, _, into| into.fill(0.0),
                |_, _, from| {
                    std::hint::black_box(from);
                },
                |_| {},
            );
        },
    )
}

#[test]
fn eight_keys_of_a_full_sound_stay_within_the_budget() {
    for rate in [48_000.0, 96_000.0] {
        let of = |own| 100.0 * timed(rate, 64, own).mean;
        let (none, sound) = (of(false), of(true));
        println!("{rate} Hz, eight keys: {none:.1}%, with a sound {sound:.1}%");
    }
    let over = kit_test::budget::over(|rate, block| timed(rate, block, true));
    assert!(over.is_empty(), "{over:?}");
}
