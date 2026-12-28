//! What the suite cannot ask, since it plays the plugin as it comes and
//! with nothing kept: that a recording's echoes are played within the
//! same limits.

use kit::{Keep, Plugin, Runner, Transport};
use kit_dsp::FirstEchoes;
use kit_room::side::ROOMS;
use kit_room::{ECHOES, KitRoom};
use kit_test::{Counting, allocations, budget, signals};
use std::sync::Arc;

#[global_allocator]
static ALLOC: Counting = Counting;

// Four recordings as long as one is ever kept, each its own.
fn kept() -> Arc<Keep> {
    let keep = Arc::new(Keep::of::<KitRoom>());
    let mut chance = 0x2545_F491u32;
    let mut next = || {
        chance ^= chance << 13;
        chance ^= chance >> 17;
        chance ^= chance << 5;
        chance as f32 / u32::MAX as f32 - 0.5
    };
    for at in 0..ROOMS {
        let sides = [0, 1].map(|_| {
            let fades = |i: usize| {
                (i as f32 / 200.0)
                    .min((9_600 - i) as f32 / 4_000.0)
                    .min(1.0)
            };
            (0..9_600).map(|i| 0.1 * next() * fades(i)).collect()
        });
        let echoes = FirstEchoes::new(sides, [-3.0; 9]).unwrap();
        let mut bytes = 2u32.to_le_bytes().to_vec();
        bytes.extend(b"{}");
        bytes.extend(echoes.bytes());
        keep.put(&format!("echoes-{}", at + 1), &bytes);
    }
    keep
}

fn playing(rate: f32, block: usize, keep: &Arc<Keep>) -> Runner<KitRoom> {
    let mut runner = Runner::<KitRoom>::new(rate, block);
    runner.keep(keep.clone());
    runner.params[ECHOES] = KitRoom::PARAMS[ECHOES].normalized(1.0);
    runner.settle();
    runner
}

fn play(runner: &mut Runner<KitRoom>, sound: &[f32], most: &mut f32) {
    runner.run(
        sound.len(),
        Transport::default(),
        |_, s, into| into.copy_from_slice(&sound[s..s + into.len()]),
        |_, _, out| *most = out.iter().fold(*most, |most, x| most.max(x.abs())),
        |_| {},
    );
}

#[test]
fn playing_a_recordings_echoes_and_going_to_anothers_allocates_nothing() {
    let sound = signals::sung(48_000.0);
    let keep = kept();
    for block in [64, 512] {
        let mut runner = playing(48_000.0, block, &keep);
        let mut most = 0.0;
        let list = |which: usize| KitRoom::PARAMS[ECHOES].normalized(which as f64);
        let count = allocations(|| {
            for (turn, chunk) in sound.chunks(block).enumerate() {
                // Another every few blocks, some before the last is there.
                if turn % 5 == 0 {
                    runner.params[ECHOES] = list(turn / 5 % (ROOMS + 1));
                }
                play(&mut runner, chunk, &mut most);
            }
        });
        assert_eq!(count, 0, "in blocks of {block}");
        assert!(most > 0.01, "it was heard: {most}");
    }
}

#[test]
fn a_recordings_echoes_are_within_the_budget_too() {
    let keep = kept();
    let over = budget::over(|rate, block| {
        budget::cost(
            rate,
            block,
            &signals::sung(rate),
            || playing(rate, block, &keep),
            |runner, chunk| play(runner, chunk, &mut 0.0),
        )
    });
    assert!(over.is_empty(), "over:\n{}", over.join("\n"));
}

#[test]
#[ignore = "says which blocks are the dearest"]
fn which_blocks_are_dear() {
    let keep = kept();
    let (rate, block) = (96_000.0, 16);
    let sound = signals::sung(rate);
    // None, one, and another every fifth of a second.
    for (said, which) in [
        ("none", [0.0, 0.0]),
        ("one", [1.0, 1.0]),
        ("turns", [1.0, 2.0]),
    ] {
        let mut times = vec![vec![]; sound.len() / block];
        for _ in 0..9 {
            let mut runner = playing(rate, block, &keep);
            for (i, (chunk, times)) in sound.chunks_exact(block).zip(&mut times).enumerate() {
                let now = which[i / 1200 % 2];
                runner.params[ECHOES] = KitRoom::PARAMS[ECHOES].normalized(now);
                let at = std::time::Instant::now();
                play(&mut runner, chunk, &mut 0.0);
                times.push(at.elapsed().as_nanos() as usize);
            }
        }
        let mut each: Vec<_> = times
            .iter_mut()
            .enumerate()
            .map(|(i, all)| {
                all.sort_unstable();
                (all[all.len() / 2] as f32 / 1666.67, i)
            })
            .collect();
        each.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("{said}: {:.1?}", &each[..12]);
    }
}
