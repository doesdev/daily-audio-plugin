//! What a sound brought in costs to play. It is in a file of its own so
//! that nothing else is being tested on the machine while it is timed.

use drip_feed::{DripFeed, RATE, RING, RUNG, SLICED, UNREST, VOICE};
use kit::{Event, Keep, Plugin, Runner, Transport};
use kit_sound::STARTERS;
use std::sync::Arc;

#[test]
fn eight_keys_of_a_full_sound_stay_within_the_budget() {
    // As many drops as they can let go, each ringing as long as it
    // can, on a sound with as much in it as is kept.
    let sound = (STARTERS.iter().map(|one| one.sound()))
        .max_by_key(|sound| sound.body.modes.len())
        .expect("a sound");
    assert!(sound.body.modes.len() >= 20);
    let ways = [(RUNG, "rung"), (SLICED, "sliced")];
    for (voice, name) in ways {
        let over = kit_test::budget::over(|rate, block| {
            let make = || {
                let mut runner = Runner::<DripFeed>::new(rate, block);
                let set = [
                    (VOICE, voice as f64),
                    (RATE, 5.0),
                    (RING, 2000.0),
                    (UNREST, 40.0),
                ];
                for (index, value) in set {
                    runner.params[index] = DripFeed::PARAMS[index].normalized(value);
                }
                let keep = Arc::new(Keep::of::<DripFeed>());
                keep.load(sound.parts());
                runner.keep(keep);
                for key in 0..8u8 {
                    let data = [0x90, 36 + 5 * key, 100];
                    runner.push(Event { offset: 0, data });
                }
                runner
            };
            let quiet = vec![0.0; rate as usize / 2];
            kit_test::budget::cost(rate, block, &quiet, make, |runner, chunk| {
                runner.run(
                    chunk.len(),
                    Transport {
                        tempo: Some(120.0),
                        ..Transport::default()
                    },
                    |_, _, into| into.fill(0.0),
                    |_, _, from| {
                        std::hint::black_box(from);
                    },
                    |_| {},
                );
            })
        });
        assert!(over.is_empty(), "{name}: {over:#?}");
    }
}
