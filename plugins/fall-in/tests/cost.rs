//! What a sound brought in costs to play. It is in a file of its own so
//! that nothing else is being tested on the machine while it is timed.

use fall_in::law::PARTIALS;
use fall_in::{DECAY, FallIn, OWN, STRAY};
use kit::{Event, Keep, Plugin, Runner, Transport};
use kit_sound::STARTERS;
use std::sync::Arc;

// `keys` ringing at once, on a sound with as many overtones as a key
// strikes.
fn full(rate: f32, block: usize, keys: u8) -> Runner<FallIn> {
    let sound = (STARTERS.iter().map(|one| one.sound()))
        .max_by_key(|sound| sound.body.modes.len())
        .expect("a sound");
    assert!(sound.body.modes.len() >= PARTIALS);
    let mut runner = Runner::<FallIn>::new(rate, block);
    for (index, plain) in [(OWN, 1.0), (DECAY, 30.0), (STRAY, 100.0)] {
        runner.params[index] = FallIn::PARAMS[index].normalized(plain);
    }
    let keep = Arc::new(Keep::of::<FallIn>());
    keep.load(sound.parts());
    runner.keep(keep);
    for key in 0..keys {
        let data = [0x90, 36 + 2 * key, 100];
        runner.push(Event { offset: 0, data });
    }
    runner
}

// A sound costs what a body does. All twelve keys an instance can ring
// are 7% of a core at 48 kHz and 14% at 96 kHz with either, which is
// over the ceiling at the higher rate and was before sounds came in.
#[test]
fn six_keys_of_a_sound_stay_within_the_budget() {
    let over = kit_test::budget::over(|rate, block| {
        let quiet = vec![0.0; rate as usize / 2];
        kit_test::budget::cost(
            rate,
            block,
            &quiet,
            || full(rate, block, 6),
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
    });
    assert!(over.is_empty(), "{over:?}");
}
