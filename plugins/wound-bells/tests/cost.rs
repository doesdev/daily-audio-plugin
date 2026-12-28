//! What a sound brought in costs to play. It is in a file of its own so
//! that nothing else is being tested on the machine while it is timed.

use kit::{Event, Keep, Plugin, Runner, Transport};
use kit_sound::STARTERS;
use std::sync::Arc;
use wound_bells::{BAR, BODY, OWN, PLAIN, RING, VOICES, WoundBells};

// `keys` at once, ringing as long as they can: of `body`, or of a sound
// with as many overtones as are kept.
fn full(rate: f32, block: usize, keys: usize, body: Option<usize>) -> Runner<WoundBells> {
    let sound = (STARTERS.iter().map(|one| one.sound()))
        .max_by_key(|sound| sound.body.modes.len())
        .expect("a sound");
    assert!(sound.body.modes.len() >= 24);
    let mut runner = Runner::<WoundBells>::new(rate, block);
    let own = body.is_none() as u8 as f64;
    let body = body.unwrap_or(BAR) as f64;
    for (index, plain) in [(OWN, own), (RING, 10.0), (BODY, body)] {
        runner.params[index] = WoundBells::PARAMS[index].normalized(plain);
    }
    let keep = Arc::new(Keep::of::<WoundBells>());
    keep.load(sound.parts());
    runner.keep(keep);
    for key in 0..keys as u8 {
        let data = [0x90, 36 + 5 * key, 100];
        runner.push(Event { offset: 0, data });
    }
    runner
}

fn cost(rate: f32, block: usize, keys: usize, body: Option<usize>) -> f64 {
    timed(rate, block, keys, body).mean
}

fn timed(rate: f32, block: usize, keys: usize, body: Option<usize>) -> kit_test::budget::Cost {
    let quiet = vec![0.0; rate as usize / 2];
    kit_test::budget::cost(
        rate,
        block,
        &quiet,
        || full(rate, block, keys, body),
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

// All eight are inside it too on a quick machine, at 9 to 10% of a core
// at 96 kHz, and most of that is their eight coils: Plain, which is
// those alone, is not far under. What all of each cost is printed.
#[test]
fn six_keys_of_a_full_sound_stay_within_the_budget() {
    for rate in [48_000.0, 96_000.0] {
        let of = |body| 100.0 * cost(rate, 64, VOICES, body);
        println!(
            "{rate} Hz, eight keys: a bar {:.1}%, Plain {:.1}%, a sound {:.1}%",
            of(Some(BAR)),
            of(Some(PLAIN)),
            of(None)
        );
    }
    let over = kit_test::budget::over(|rate, block| timed(rate, block, 6, None));
    assert!(over.is_empty(), "{over:?}");
}

// What rides on a coil is what is new, and is to stay cheap: all
// twenty-four overtones of a sound against a bar's two more coils.
#[test]
fn a_full_sound_costs_no_more_than_a_bar() {
    let bar = cost(48_000.0, 64, VOICES, Some(BAR));
    let sound = cost(48_000.0, 64, VOICES, None);
    assert!(sound < bar, "a sound {sound}, a bar {bar}");
}
