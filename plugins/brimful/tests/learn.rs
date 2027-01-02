//! What Learn promises: the broad settings it finds are found by
//! playing the song's loudest stretch, bring it to the mark asked for,
//! do no more harm than the settings Brimful opens with, and are put
//! once and by the page alone.

use brimful::{AIM, Brimful, GAIN_IN, HOLD, OUTPUT, PUSH, RISE, SIDES};
use kit::aim::{AIMS, Found, LIMITER, find, loudest, most_at};
use kit::{Desk, Keep, Plugin, Runner, Shared, Spec, Transport};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

const RATE: f32 = 48_000.0;

fn settings(set: &[(usize, f64)]) -> Vec<f64> {
    let mut settings = Spec::of::<Brimful>().defaults();
    for (index, plain) in set {
        settings[*index] = Brimful::PARAMS[*index].normalized(*plain);
    }
    settings
}

fn plain(found: &Found, index: usize) -> f64 {
    let (_, norm) = found.sets.iter().find(|(at, _)| *at == index).unwrap();
    Brimful::PARAMS[index].plain(*norm)
}

fn sound(seconds: f32) -> Vec<Vec<f32>> {
    let mix = kit_test::signals::made_mix(RATE, seconds);
    vec![mix.clone(), mix]
}

fn learned(sound: &[Vec<f32>], set: &[(usize, f64)], open_db: f32) -> Option<Found> {
    find::<Brimful>(&LIMITER, &settings(set), sound, RATE, open_db, &|| true)
}

// The sound as it comes out with what was found put.
fn out_of(found: &Found, set: &[(usize, f64)], sound: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let mut runner = Runner::<Brimful>::new(RATE, 256);
    runner.params.copy_from_slice(&settings(set));
    for (index, norm) in &found.sets {
        runner.params[*index] = *norm;
    }
    runner.settle();
    let late = runner.latency() as usize;
    let long: Vec<Vec<f32>> = sound
        .iter()
        .map(|side| side.iter().copied().chain(vec![0.0; late]).collect())
        .collect();
    let out = runner.render(&long, long[0].len(), 256);
    out.iter().map(|side| side[late..].to_vec()).collect()
}

#[test]
fn what_is_found_comes_out_at_the_mark_and_does_no_more_harm_than_it_opens_with() {
    let sound = sound(5.0);
    let set = [(OUTPUT, -1.0)];
    for open_db in [9.0, 7.0] {
        let found = learned(&sound, &set, open_db).unwrap();
        let loud = loudest(RATE, &out_of(&found, &set, &sound));
        assert!((loud - found.loud).abs() < 0.01, "{loud} {found:?}");
        assert!(found.loud <= -1.0 - open_db + 0.1, "{found:?}");
        assert!(found.harm <= most_at(open_db), "{found:?}");
        // At the mark, or stopped short of it for the harm it would do.
        assert!(
            (found.loud - found.asked).abs() <= 0.1 || found.harm > 0.3 * most_at(open_db),
            "{found:?}"
        );
        if let Some(plain) = found.plain_harm {
            assert!(found.harm <= plain + 0.05, "{found:?}");
        }
        assert!(found.says.len() <= LIMITER.choices.len(), "{found:?}");
    }
}

#[test]
fn a_mark_that_costs_too_much_is_stopped_short_of_and_said_to_be() {
    // Sparse clicks: nearly all peak, so as loud as that they are mostly
    // what was done to them.
    let clicks: Vec<f32> = (0..(5.0 * RATE) as usize)
        .map(|i| {
            let since = (i % 12_000) as f32 / RATE;
            0.9 * (-since * 900.0).exp() * (since * 9000.0).sin()
        })
        .collect();
    let sound = vec![clicks; 2];
    let found = learned(&sound, &[(OUTPUT, -1.0)], 4.0).unwrap();
    assert!(found.harm <= most_at(4.0), "{found:?}");
    assert!(found.loud < found.asked - 0.1, "{found:?}");
}

#[test]
fn what_is_not_its_to_set_stays_as_it_was_and_what_stood_before_makes_no_odds() {
    let sound = sound(4.5);
    let one = learned(&sound, &[(OUTPUT, -1.0), (RISE, 1.0)], 9.0).unwrap();
    for index in [OUTPUT, RISE, AIM] {
        assert!(one.sets.iter().all(|(at, _)| *at != index), "{one:?}");
    }
    // Learned again on top of other settings of its own, it finds the same.
    let moved = [
        (OUTPUT, -1.0),
        (RISE, 1.0),
        (GAIN_IN, 11.0),
        (PUSH, 9.0),
        (HOLD, 30.0),
        (SIDES, 10.0),
    ];
    let again = learned(&sound, &moved, 9.0).unwrap();
    assert_eq!(one.sets, again.sets);
}

#[test]
fn of_silence_or_too_little_nothing_is_found_and_told_to_stop_it_does() {
    assert_eq!(learned(&vec![vec![0.0; 300_000]; 2], &[], 8.0), None);
    assert_eq!(learned(&sound(2.0), &[], 8.0), None);
    let quit = find::<Brimful>(&LIMITER, &settings(&[]), &sound(5.0), RATE, 8.0, &|| false);
    assert_eq!(quit, None);
}

#[test]
fn the_marks_go_from_open_to_slammed_and_allow_more_harm_as_they_go() {
    for two in AIMS.windows(2) {
        assert!(two[0].open_db > two[1].open_db && two[0].most < two[1].most);
        let between = most_at((two[0].open_db + two[1].open_db) / 2.0);
        assert!(two[0].most < between && between < two[1].most, "{between}");
    }
    assert_eq!(most_at(14.0), AIMS[0].most);
    assert_eq!(most_at(4.0), AIMS[AIMS.len() - 1].most);
}

struct Open {
    shared: Arc<Shared>,
    desk: Desk,
    runner: Runner<Brimful>,
}

impl Open {
    fn new() -> Self {
        let spec = Spec::of::<Brimful>();
        let shared = Arc::new(Shared::new(&spec));
        let keep = Arc::new(Keep::of::<Brimful>());
        let desk = Desk::of::<Brimful>(&shared, &keep).expect("it has a side");
        let runner = Runner::<Brimful>::joined(RATE, 512, desk.common().as_ref());
        Self {
            shared,
            desk,
            runner,
        }
    }

    fn tell(&self, what: &str) {
        self.desk
            .reach()
            .hear(&json!({ "learn": what }).to_string());
    }

    // Plays `sound` no faster than the side can take it.
    fn play(&mut self, sound: &[Vec<f32>]) {
        for at in (0..sound[0].len()).step_by(24_000) {
            let n = 24_000.min(sound[0].len() - at);
            let part: Vec<Vec<f32>> = sound.iter().map(|side| side[at..at + n].to_vec()).collect();
            self.runner.render(&part, n, 512);
            std::thread::sleep(Duration::from_millis(80));
        }
    }

    // The next thing it says of `is`. What it finds is the promise here and
    // not how soon: unoptimised, beside other tests on a small machine, it
    // takes over a minute.
    fn until(&self, is: &str) -> Value {
        let since = Instant::now();
        while since.elapsed() < Duration::from_secs(300) {
            for said in self.desk.reach().all_said() {
                let mut said: Value = serde_json::from_str(&said).unwrap();
                if said["learn"]["is"] == is {
                    return said["learn"].take();
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("it never said {is}");
    }
}

#[test]
fn it_learns_from_what_plays_and_moves_nothing_by_itself() {
    let mut open = Open::new();
    open.tell("start");
    open.until("listening");
    // A quiet stretch and then the loud one: the loud one is what counts.
    let loud = sound(6.0);
    let quiet: Vec<Vec<f32>> = loud
        .iter()
        .map(|side| side.iter().map(|x| 0.1 * x).collect())
        .collect();
    let before = open.shared.values()[GAIN_IN];
    open.play(&quiet);
    open.play(&loud);
    open.play(&quiet);
    // What it says last, not what it said as it began.
    std::thread::sleep(Duration::from_millis(400));
    let told = open.desk.reach().all_said().pop().unwrap();
    let told = serde_json::from_str::<Value>(&told).unwrap()["learn"].take();
    let most = loudest(RATE, &loud);
    assert!(
        (told["loud"].as_f64().unwrap() as f32 - most).abs() < 0.5,
        "{told} {most}"
    );
    open.tell("enough");
    open.until("working");
    let found = open.until("found");
    assert!(
        found["sets"].as_array().unwrap().len() == LIMITER.plain.len() + 1,
        "{found}"
    );
    assert!(
        found["harm"].as_f64().is_some() && found["asked"].as_f64().is_some(),
        "{found}"
    );
    // It is the page's to put: nothing has moved.
    assert_eq!(open.shared.values()[GAIN_IN], before);
}

#[test]
fn with_too_little_heard_it_says_so_and_stopped_it_says_nothing_more() {
    let mut open = Open::new();
    open.tell("start");
    open.until("listening");
    open.play(&sound(1.0));
    open.tell("enough");
    let failed = open.until("failed");
    assert!(
        failed["why"].as_str().unwrap().contains("four seconds"),
        "{failed}"
    );
    open.tell("start");
    open.until("listening");
    open.tell("stop");
    open.until("nothing");
}

#[test]
fn listening_changes_nothing_of_the_sound() {
    let sound = sound(1.0);
    let plays = |listens: bool| {
        let mut open = Open::new();
        if listens {
            open.tell("start");
            open.until("listening");
        }
        open.runner.render(&sound, sound[0].len(), 512)
    };
    assert_eq!(plays(false), plays(true));
    let _ = Transport::default();
}

// Every mark on every recording to hand, each two sides at 48 kHz as 32
// bit floats, in the folder `PLAYED_LEARN` names.
// `PLAYED_LEARN=/dir cargo test --release -p brimful --test learn recordings -- --ignored --nocapture`
#[test]
#[ignore]
fn what_is_found_for_recordings_at_every_mark() {
    let Ok(folder) = std::env::var("PLAYED_LEARN") else {
        println!("no recordings: set PLAYED_LEARN");
        return;
    };
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "f32"))
        .collect();
    files.sort();
    let rows: Vec<Vec<String>> = files.chunks(4).flat_map(|files| std::thread::scope(|scope| {
        let work: Vec<_> = files
            .iter()
            .map(|path| {
                scope.spawn(move || {
                    let bytes = std::fs::read(path).unwrap();
                    let all: Vec<f32> = bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
                    let sides = [0, 1].map(|side| all.iter().skip(side).step_by(2).copied().collect::<Vec<f32>>());
                    let stretch = loudest_of(&sides);
                    let name = path.file_stem().unwrap().to_string_lossy().to_string();
                    AIMS.iter()
                        .map(|aim| {
                            let since = Instant::now();
                            let Some(found) = learned(&stretch, &[(OUTPUT, -1.0)], aim.open_db) else {
                                return format!("{name}\t{}\tnothing", aim.name);
                            };
                            format!(
                                "{name}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{}\t{:+.2}\t{}\t{:.1}s\t{}",
                                aim.name,
                                found.asked,
                                found.loud,
                                plain(&found, GAIN_IN),
                                found.harm,
                                found.plain_harm.map_or("none".into(), |harm| format!("{harm:.2}")),
                                found.fronts,
                                found.played,
                                since.elapsed().as_secs_f32(),
                                found.says.join("; ")
                            )
                        })
                        .collect()
                })
            })
            .collect();
        work.into_iter().map(|one| one.join().unwrap()).collect::<Vec<_>>()
    })).collect();
    println!("piece\tmark\tasked\tgot\tinput\tharm\tplain\tfronts\tplayed\ttook\twhat");
    rows.iter().flatten().for_each(|row| println!("{row}"));
}

// The eight seconds round the loudest three, as the side keeps them.
fn loudest_of(sides: &[Vec<f32>; 2]) -> Vec<Vec<f32>> {
    let step = (RATE / 2.0) as usize;
    let long = (8.0 * RATE) as usize;
    let at = (0..sides[0].len().saturating_sub(long).max(1))
        .step_by(step)
        .map(|at| {
            let end = (at + long).min(sides[0].len());
            (
                at,
                loudest(
                    RATE,
                    &[sides[0][at..end].to_vec(), sides[1][at..end].to_vec()],
                ),
            )
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0;
    let end = (at + long).min(sides[0].len());
    sides.iter().map(|side| side[at..end].to_vec()).collect()
}

// Where the time goes: `cargo test --release -p brimful --test learn time_goes -- --ignored --nocapture`
#[test]
#[ignore]
fn where_the_time_goes() {
    let sound = sound(8.0);
    let took = |what: &str, work: &mut dyn FnMut()| {
        let since = Instant::now();
        work();
        println!("{what}: {:.0} ms", since.elapsed().as_secs_f64() * 1e3);
    };
    let mut runner = Runner::<Brimful>::new(RATE, 512);
    took("made afresh", &mut || runner.settle());
    let mut out = Vec::new();
    took("played", &mut || {
        out = runner.render(&sound, sound[0].len(), 512)
    });
    took("loudness", &mut || {
        loudest(RATE, &out);
    });
    took("damage, one side", &mut || {
        kit_dsp::heard::heard(RATE, &sound[0], &out[0]);
    });
}

#[test]
fn a_mark_can_be_taken_from_a_record_that_plays() {
    kit_test::learn::takes_a_mark_from_a_record::<Brimful>();
}
