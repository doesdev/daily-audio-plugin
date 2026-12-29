//! Chains of plugins that only wait or turn the sound down, so that
//! what a chain itself does to the sound is all there is to see.

use kit_chain::parts::{Kind, Parter};
use kit_chain::plan::{Joint, LANES, Place, Plan, SEATS, STEPS, Seated};
use kit_chain::stage::{Change, Ends, Plays, Post, Seat, Song, Stage, Who};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;
const QUIET: [f32; BLOCK] = [0.0; BLOCK];
const BACK: usize = 4096;

struct Waits {
    kept: VecDeque<[f32; 2]>,
    gain: f32,
}

impl Plays for Waits {
    fn play(&mut self, [l, r]: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        for (l, r) in l.iter_mut().zip(r) {
            self.kept.push_back([*l, *r]);
            let [a, b] = self.kept.pop_front().unwrap_or_default();
            (*l, *r) = (a * self.gain, b * self.gain);
        }
    }
}

fn seat(late: usize, gain: f32) -> Option<Seat> {
    let mut kept = VecDeque::with_capacity(late + 1);
    kept.extend(std::iter::repeat_n([0.0; 2], late));
    let who = Who::Plays(Box::new(Waits { kept, gain }));
    Some(Seat::new(who, BACK, BLOCK))
}

fn seated(lates: &[usize]) -> [Seated; SEATS] {
    std::array::from_fn(|i| Seated {
        late: lates.get(i).copied(),
        ..Seated::default()
    })
}

struct Set {
    stage: Stage,
    post: Post,
    at: usize,
}

impl Set {
    fn of(places: &[Place], who: &[(usize, f32)], told: usize) -> (Self, usize) {
        let lates: Vec<usize> = who.iter().map(|w| w.0).collect();
        let plan = Plan::of(places, &seated(&lates), told);
        let late = plan.late;
        let seats = who.iter().map(|w| seat(w.0, w.1)).enumerate().collect();
        let mut set = Self {
            stage: Stage::new(RATE, BLOCK, BACK),
            post: Post::default(),
            at: 0,
        };
        assert!(
            set.post
                .send(Box::new(Change {
                    plan,
                    seats,
                    at_once: false,
                }))
                .is_none()
        );
        // Past the fade in, with nothing to hear.
        set.play(4096, |_| 0.0);
        assert!(set.post.take().is_some());
        set.at = 0;
        (set, late)
    }

    // Plays `n` samples of `sound`, in blocks of no even size: left as
    // it is and right the other way up. Gives back the left, having
    // seen that the right is its mirror.
    fn play(&mut self, n: usize, sound: impl Fn(usize) -> f32) -> Vec<f32> {
        let mut out = Vec::with_capacity(n);
        for (k, size) in [64, 1, 37, 64, 13].into_iter().cycle().enumerate() {
            let size = size.min(n - out.len());
            if size == 0 {
                break;
            }
            let mut l: Vec<f32> = (0..size).map(|i| sound(self.at + i)).collect();
            let mut r: Vec<f32> = l.iter().map(|x| -x).collect();
            self.stage
                .play(&self.post, [&mut l, &mut r], [&QUIET; 2], &Song::default());
            for (l, r) in l.iter().zip(&r) {
                assert_eq!(*l, -r, "block {k}");
            }
            self.at += size;
            out.extend(l);
        }
        out
    }
}

fn noise(i: usize) -> f32 {
    let x = (i as u32 + 1).wrapping_mul(0x9e37_79b9);
    ((x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b) >> 8) as f32 / 8_388_608.0 - 1.0
}

use Place::{Alike, Outs, Parted, Step};

fn chains() -> Vec<(&'static str, Vec<Place>, Vec<usize>)> {
    vec![
        ("nothing", vec![], vec![]),
        ("one that is not late", vec![Step(0)], vec![0]),
        ("three", vec![Step(2), Step(0), Step(1)], vec![5, 100, 64]),
        ("a seat nobody is in", vec![Step(0), Step(7)], vec![9]),
        (
            "a split with nothing in it",
            vec![Alike(vec![vec![]; 3])],
            vec![],
        ),
        ("a split with no lanes", vec![Alike(vec![])], vec![]),
        (
            "lanes that are not as late as one another",
            vec![Alike(vec![vec![0, 1], vec![2], vec![], vec![]])],
            vec![100, 7, 13],
        ),
        (
            "one split straight after another",
            vec![
                Step(0),
                Alike(vec![vec![1], vec![]]),
                Alike(vec![vec![], vec![2]]),
                Step(3),
            ],
            vec![3, 200, 65, 1],
        ),
    ]
}

#[test]
fn a_chain_of_things_that_do_nothing_gives_back_what_it_was_given_as_late_as_it_says() {
    for (what, places, lates) in chains() {
        for told in [0, 500] {
            let who: Vec<_> = lates.iter().map(|late| (*late, 1.0)).collect();
            let (mut set, late) = Set::of(&places, &who, told);
            assert!(late >= told, "{what}");
            let out = set.play(3000, noise);
            for (i, x) in out.iter().enumerate() {
                let want = if i < late { 0.0 } else { noise(i - late) };
                assert!(
                    (x - want).abs() < 1e-6,
                    "{what}, told {told}, {i}: {x} {want}"
                );
            }
        }
    }
}

#[test]
fn a_chain_is_as_late_as_the_latest_road_through_it() {
    let late = |places: &[Place], lates: &[usize]| Plan::of(places, &seated(lates), 0).late;
    assert_eq!(late(&[Step(0), Step(1)], &[5, 6]), 11);
    let split = [Alike(vec![vec![0, 1], vec![2], vec![]]), Step(3)];
    assert_eq!(late(&split, &[5, 6, 100, 1]), 101);
}

#[test]
fn a_lane_is_one_share_of_the_sound() {
    let places = [Alike(vec![vec![0], vec![1], vec![], vec![]])];
    let (mut set, _) = Set::of(&places, &[(0, 0.0), (0, 3.0)], 0);
    let out = set.play(500, noise);
    // None of it, three of it, and the sound itself twice.
    for (i, x) in out.iter().enumerate() {
        assert!((x - noise(i) * 5.0 / 4.0).abs() < 1e-6);
    }
}

#[test]
fn what_a_plan_takes_is_never_after_it() {
    for (what, places, lates) in chains() {
        let plan = Plan::of(&places, &seated(&lates), 0);
        let mut run = Vec::new();
        for node in &plan.nodes {
            for tap in &node.takes {
                let there = match tap.from {
                    Joint::In | Joint::Key => true,
                    Joint::After(seat) | Joint::Lane(seat, _) => run.contains(&seat),
                };
                assert!(there, "{what}: {node:?}");
            }
            run.push(node.seat);
        }
    }
}

#[test]
fn one_plan_fades_to_another_with_no_jump_and_nothing_made_or_freed() {
    // A step turned right down is left out: what follows it is held to
    // the lateness it had, so nothing slides under the fade.
    let who = [(100, 0.25), (50, 1.0)];
    let (mut set, late) = Set::of(&[Step(0), Step(1)], &who, 0);
    let slow = |i: usize| (i as f32 * 0.01).sin();
    let before = set.play(3000, slow);

    let mut held = seated(&[100, 50]);
    held[1].no_sooner = 100;
    // It runs on, unheard, until the fade is over.
    let mut plan = Plan::of(&[Step(1)], &held, late);
    assert_eq!(plan.late, late);
    let first = Plan::of(&[Step(0), Step(1)], &held, late).nodes[0].clone();
    plan.nodes.insert(0, first);
    let change = Box::new(Change {
        plan,
        seats: Vec::new(),
        at_once: false,
    });
    set.post.send(change);
    let mut out = vec![0.0f32; 4800];
    let mut other = out.clone();
    let made = kit_test::allocations(|| {
        for (at, (l, r)) in out.chunks_mut(48).zip(other.chunks_mut(48)).enumerate() {
            for (i, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                *l = slow(3000 + at * 48 + i);
                *r = -*l;
            }
            set.stage
                .play(&set.post, [l, r], [&QUIET; 2], &Song::default());
        }
    });
    assert_eq!(made, 0);
    let all: Vec<f32> = before.iter().chain(&out).copied().collect();
    let jump = all[late + 1..]
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0f32, f32::max);
    // The sine's own steepest step, and what the fade adds to it.
    assert!(jump < 0.01 + 0.75 / 960.0 + 1e-4, "{jump}");
    // It is what goes into the second step that is faded, and that one
    // is 50 late itself.
    for (i, x) in all.iter().enumerate().skip(3000 + 960 + 50) {
        assert!((x - slow(i - late)).abs() < 1e-6, "{i}");
    }

    // The one left out can now go, and nobody hears it.
    assert!(set.post.take().is_some());
    let plan = Plan::of(&[Step(1)], &held, late);
    let seats = vec![(0, None)];
    set.post.send(Box::new(Change {
        plan,
        seats,
        at_once: false,
    }));
    set.at = 7800;
    let after = set.play(3000, slow);
    for (i, x) in after.iter().enumerate() {
        assert!((x - slow(7800 + i - late)).abs() < 1e-6, "{i}");
    }
    let gone = set.post.take().expect("it is given back");
    assert!(gone.seats[0].1.is_some(), "to be let go of here");
}

#[test]
fn as_many_as_a_chain_holds_play_one_after_another_and_make_nothing() {
    const { assert!(STEPS >= 64) }
    let who: Vec<(usize, f32)> = (0..STEPS).map(|i| (i % 5, 1.0)).collect();
    let places: Vec<Place> = (0..STEPS).map(Step).collect();
    let (mut set, late) = Set::of(&places, &who, 0);
    assert_eq!(late, who.iter().map(|w| w.0).sum::<usize>());
    let out = set.play(4000, noise);
    for (i, x) in out.iter().enumerate().skip(late) {
        assert_eq!(*x, noise(i - late), "{i}");
    }
    let (mut l, mut r) = ([0.1; BLOCK], [0.1; BLOCK]);
    let made = kit_test::allocations(|| {
        for _ in 0..200 {
            let sound = [&mut l[..], &mut r[..]];
            set.stage
                .play(&set.post, sound, [&QUIET; 2], &Song::default());
        }
    });
    assert_eq!(made, 0);
}

#[test]
fn a_full_chain_never_takes_more_than_there_are_joints() {
    // Splits one after another, empty but for one lane each: were each
    // road kept apart there would be a thousand of them by the end.
    let places: Vec<Place> = (0..STEPS)
        .map(|seat| {
            let mut lanes = vec![vec![]; LANES];
            lanes[0].push(seat);
            Alike(lanes)
        })
        .collect();
    let lates: Vec<usize> = (0..STEPS).map(|i| i * 3).collect();
    let plan = Plan::of(&places, &seated(&lates), 0);
    let most = plan.nodes.iter().map(|n| n.takes.len()).max().unwrap();
    assert!(most <= 1 + STEPS && plan.gives.len() <= 1 + STEPS, "{most}");
}

// Adds one to what comes to it, and has two more sounds of its own: twos
// for the first lane but one and threes for the next.
struct Drums {
    kept: VecDeque<[f32; 2]>,
    sounds: [Vec<f32>; 2],
}

impl Plays for Drums {
    fn play(&mut self, [l, r]: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        for (l, r) in l.iter_mut().zip(r) {
            self.kept.push_back([*l, *r]);
            let [a, b] = self.kept.pop_front().unwrap_or_default();
            (*l, *r) = (a + 1.0, b + 1.0);
        }
    }

    fn apart(&self, lane: usize) -> Option<[&[f32]; 2]> {
        let sound = self.sounds.get(lane.checked_sub(1)?)?;
        Some([sound, sound])
    }
}

// What comes out of `places` with the drums in seat 0, which are 40
// samples late, and in the others what makes it as much louder.
fn drummed(places: &[Place], who: &[(usize, f32)]) -> f32 {
    let mut lates = vec![40];
    lates.extend(who.iter().map(|w| w.0));
    let mut seated = seated(&lates);
    seated[0].apart = LANES - 1;
    let plan = Plan::of(places, &seated, 0);
    let mut stage = Stage::new(RATE, BLOCK, BACK);
    let kept = VecDeque::from(vec![[0.0; 2]; 40]);
    let sounds = [2.0, 3.0].map(|x| vec![x; BLOCK]);
    let drums = Who::Plays(Box::new(Drums { kept, sounds }));
    let mut seats = vec![(
        0,
        Seat::new(drums, BACK, BLOCK).with_apart(LANES - 1, BACK, BLOCK),
    )];
    for (at, (late, gain)) in who.iter().enumerate() {
        seats.push((at + 1, seat(*late, *gain).expect("a seat")));
    }
    stage.put(plan, seats);
    let mut last = 0.0;
    for _ in 0..60 {
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let sound = [&mut l[..], &mut r[..]];
        stage.play(&Post::default(), sound, [&QUIET; 2], &Song::default());
        assert_eq!(l, r);
        last = l[BLOCK - 1];
    }
    last
}

// What it is, the chain, who is in it after the drums and what is heard.
type Down = (&'static str, Vec<Place>, Vec<(usize, f32)>, f32);

#[test]
fn what_an_instrument_plays_into_a_lane_goes_there_and_is_lost_nowhere() {
    let ten = (7, 10.0);
    let empty = |lanes: usize| Outs(vec![vec![]; lanes]);
    let cases: Vec<Down> = vec![
        ("no split at all", vec![Step(0)], vec![], 6.0),
        (
            "lanes with nothing in them",
            vec![Step(0), empty(3)],
            vec![],
            6.0,
        ),
        (
            "each lane has its own",
            vec![Step(0), Outs(vec![vec![], vec![1], vec![2]])],
            vec![ten, (90, 100.0)],
            1.0 + 20.0 + 300.0,
        ),
        (
            "what has no lane there stays with the rest",
            vec![Step(0), Outs(vec![vec![1], vec![]])],
            vec![ten],
            10.0 + 2.0 + 30.0,
        ),
        (
            "a step before the split has only the rest",
            vec![Step(0), Step(1), empty(3)],
            vec![ten],
            10.0 + 2.0 + 3.0,
        ),
        (
            "a step with no split after it has all of it",
            vec![Step(0), Step(1)],
            vec![ten],
            60.0,
        ),
        (
            "nor is one that comes before the instrument one",
            vec![empty(3), Step(0), Step(1)],
            vec![ten],
            60.0,
        ),
        (
            "all of a lane goes through what is in it, and on as one",
            vec![
                Step(0),
                Outs(vec![vec![], vec![1], vec![]]),
                Step(2),
                empty(3),
            ],
            vec![ten, (0, 2.0)],
            2.0 * (1.0 + 20.0 + 3.0),
        ),
        (
            "past other lanes on the way",
            vec![Step(0), Alike(vec![vec![1], vec![], vec![]]), empty(3)],
            vec![(7, 4.0)],
            (4.0 + 1.0 + 1.0) / 3.0 + 2.0 + 3.0,
        ),
        (
            "out of a lane itself",
            vec![
                Alike(vec![vec![0, 1], vec![]]),
                Outs(vec![vec![], vec![2], vec![]]),
            ],
            vec![ten, (0, 100.0)],
            (10.0 + 200.0 + 3.0) / 2.0,
        ),
    ];
    for (what, places, who, wanted) in cases {
        let heard = drummed(&places, &who);
        assert!(
            (heard - wanted).abs() < 1e-4,
            "{what}: {heard} for {wanted}"
        );
    }
}

#[test]
fn an_instrument_heard_alone_is_heard_whole() {
    let mut seated = seated(&[40, 7]);
    seated[0].apart = LANES - 1;
    let places = [Step(0), Outs(vec![vec![], vec![1]])];
    let plan = Plan::of(&places, &seated, 0).alone(0, &seated[0]);
    let from: Vec<Joint> = plan.gives.iter().map(|tap| tap.from).collect();
    let mut all = vec![Joint::After(0)];
    all.extend((1..LANES).map(|lane| Joint::Lane(0, lane)));
    assert_eq!(from, all);
    assert!(
        plan.gives
            .iter()
            .all(|tap| (tap.back, tap.gain) == (7, 1.0))
    );
}

#[test]
fn a_sidechain_hears_all_of_an_instrument_whatever_lanes_it_goes_down() {
    let mut seated = seated(&[40, 7]);
    seated[0].apart = LANES - 1;
    seated[1].key = Some(Joint::After(0));
    let places = [Step(0), Outs(vec![vec![1], vec![]])];
    let plan = Plan::of(&places, &seated, 0);
    assert_eq!(plan.nodes[1].keys.len(), LANES);
}

// What went through a split of this kind alone, left and right, with a
// step in each lane, and how late it says it is.
fn split(kind: Kind, gains: &[f32], sound: &[[f32; 2]]) -> (Vec<[f32; 2]>, usize) {
    let parter = Parter::new(RATE, kind);
    let mut lates = seated(&vec![0; gains.len()]);
    lates[20].late = Some(parter.late());
    let lanes = (0..kind.lanes()).map(|k| match k < gains.len() {
        true => vec![k],
        false => vec![],
    });
    let plan = Plan::of(&[Parted(20, lanes.collect())], &lates, 0);
    let late = plan.late;
    let mut seats: Vec<_> = gains.iter().map(|g| seat(0, *g)).enumerate().collect();
    let parts = Seat::new(
        Who::Parts(Box::new(parter), Arc::new(Ends::new(kind))),
        BACK,
        BLOCK,
    );
    seats.push((20, Some(parts)));
    let (mut stage, post) = (Stage::new(RATE, BLOCK, BACK), Post::default());
    post.send(Box::new(Change {
        plan,
        seats,
        at_once: false,
    }));
    let mut out = Vec::new();
    for sound in [&[[0.0; 2]; 4096][..], sound] {
        out.clear();
        for part in sound.chunks(BLOCK) {
            let mut l: Vec<f32> = part.iter().map(|x| x[0]).collect();
            let mut r: Vec<f32> = part.iter().map(|x| x[1]).collect();
            stage.play(&post, [&mut l, &mut r], [&QUIET; 2], &Song::default());
            out.extend(l.iter().zip(&r).map(|(l, r)| [*l, *r]));
        }
    }
    (out, late)
}

fn db(sound: impl Iterator<Item = f32>) -> f32 {
    let (sum, n) = sound.fold((0.0f64, 0), |(sum, n), x| {
        (sum + f64::from(x) * f64::from(x), n + 1)
    });
    10.0 * (sum / n as f64).max(1e-20).log10() as f32
}

// By pitch, with a border at each of these.
fn at(borders: &[f32]) -> Kind {
    Kind::Pitch {
        bands: borders.len() + 1,
        ends: std::array::from_fn(|k| borders.get(k).copied().unwrap_or(1000.0)),
    }
}

const FOUR: [f32; 3] = [150.0, 900.0, 5000.0];
const EIGHT: [f32; 7] = [60.0, 120.0, 300.0, 700.0, 1800.0, 4500.0, 10_000.0];

#[test]
fn every_split_with_empty_lanes_adds_back_to_the_sound() {
    // Drums of a kind: a burst every so often, over a held chord.
    let sound: Vec<[f32; 2]> = (0..48_000)
        .map(|i| {
            let t = i as f32 / RATE;
            let hit = (-((i % 12_000) as f32) / 900.0).exp() * noise(i);
            let held = [110.0, 277.0, 660.0].map(|hz| (t * hz * std::f32::consts::TAU).sin());
            let held = held.iter().sum::<f32>() * 0.15;
            [0.5 * hit + held, 0.3 * hit - 0.5 * held]
        })
        .collect();
    // What a single can hold of a sound this loud is about -150.
    for (kind, within) in [
        (at(&FOUR), -140.0),
        (at(&[200.0]), -140.0),
        (at(&EIGHT), -140.0),
        (Kind::MidSide, -140.0),
        (Kind::Hits, -130.0),
    ] {
        for lanes in [0, kind.lanes()] {
            let (out, late) = split(kind, &vec![1.0; lanes], &sound);
            let off = out[late..]
                .iter()
                .zip(&sound)
                .flat_map(|(y, x)| [y[0] - x[0], y[1] - x[1]]);
            let off = db(off);
            println!("{kind:?}, {lanes} lanes: {off:.0} dB, {late} late");
            assert!(off < within, "{kind:?}, {lanes} lanes: {off} dB");
        }
    }
}

#[test]
fn each_lane_has_its_own_part_of_the_sound() {
    let tone = |hz: f32, side: f32| -> Vec<[f32; 2]> {
        (0..24_000)
            .map(|i| {
                let x = (i as f32 * hz / RATE * std::f32::consts::TAU).sin();
                [x, x * side]
            })
            .collect()
    };
    let hit: Vec<[f32; 2]> = (0..24_000)
        .map(|i| [if i == 12_000 { 1.0 } else { 0.0 }; 2])
        .collect();
    let cases = [
        (at(&FOUR), tone(60.0, 1.0), 0),
        (at(&FOUR), tone(400.0, 1.0), 1),
        (at(&FOUR), tone(2000.0, 1.0), 2),
        (at(&FOUR), tone(12_000.0, 1.0), 3),
        (at(&EIGHT), tone(30.0, 1.0), 0),
        (at(&EIGHT), tone(90.0, 1.0), 1),
        (at(&EIGHT), tone(200.0, 1.0), 2),
        (at(&EIGHT), tone(500.0, 1.0), 3),
        (at(&EIGHT), tone(1200.0, 1.0), 4),
        (at(&EIGHT), tone(3000.0, 1.0), 5),
        (at(&EIGHT), tone(7000.0, 1.0), 6),
        (at(&EIGHT), tone(15_000.0, 1.0), 7),
        (Kind::MidSide, tone(500.0, 1.0), 0),
        (Kind::MidSide, tone(500.0, -1.0), 1),
        (Kind::Hits, hit, 0),
        (Kind::Hits, tone(300.0, 1.0), 1),
    ];
    for (kind, sound, lane) in cases {
        for k in 0..kind.lanes() {
            let mut gains = vec![0.0; kind.lanes()];
            gains[k] = 1.0;
            let (out, _) = split(kind, &gains, &sound);
            // Past the start of a tone, which is a hit of its own.
            let heard = |s: &[[f32; 2]]| db(s[8_000..].iter().map(|x| x[0]));
            let less = heard(&out) - heard(&sound);
            println!("{kind:?}, lane {k} of a sound for {lane}: {less:.0} dB");
            match k == lane {
                true => assert!(less.abs() < 1.5, "{kind:?} {k}: {less} dB"),
                false => assert!(less < -15.0, "{kind:?} {k}: {less} dB"),
            }
        }
    }
}

#[test]
fn the_borders_of_a_split_by_pitch_move_without_a_jump_and_without_being_later() {
    let at = |hz: f32| at(&[hz]);
    assert!(at(400.0).turns_to(&at(700.0)));
    assert!(!at(400.0).turns_to(&at(60.0)), "that takes a longer filter");
    assert!(!at(400.0).turns_to(&Kind::MidSide));
    let mut parter = Parter::new(RATE, at(400.0));
    let late = parter.late();
    let mut lanes: [[Vec<f32>; 2]; LANES] =
        std::array::from_fn(|_| std::array::from_fn(|_| vec![0.0; BLOCK]));
    let tone = |i: usize| (i as f32 * 550.0 / RATE * std::f32::consts::TAU).sin();
    let mut low = Vec::with_capacity(600 * BLOCK);
    let made = kit_test::allocations(|| {
        for block in 0..600 {
            if block == 300 {
                parter.turn(at(700.0));
            }
            let sound: [f32; BLOCK] = std::array::from_fn(|i| tone(block * BLOCK + i));
            parter.part([&sound, &sound], &mut lanes, BLOCK);
            let sum = (0..BLOCK).map(|i| lanes[0][0][i] + lanes[1][0][i]);
            for (i, x) in sum.enumerate() {
                let at = block * BLOCK + i;
                if at > late {
                    assert!((x - tone(at - late)).abs() < 1e-5, "{at}");
                }
            }
            low.extend_from_slice(&lanes[0][0]);
        }
    });
    assert_eq!(made, 0);
    assert_eq!(parter.late(), late);
    let before = db(low[10_000..19_000].iter().copied());
    let after = db(low[30_000..].iter().copied());
    assert!(after > before + 6.0, "{before} then {after} dB");
    let steepest = low[2000..].windows(2).map(|w| (w[1] - w[0]).abs());
    assert!(steepest.fold(0.0f32, f32::max) < 0.08);
}

#[test]
fn a_split_waits_as_long_as_the_narrowest_of_its_bands_needs_wherever_that_is() {
    let late = |borders: &[f32]| Parter::new(RATE, at(borders)).late();
    // One narrow band moved up among wide ones, however many there are.
    let wide = [400.0, 1500.0, 3000.0, 5000.0, 8000.0, 11_000.0, 15_000.0];
    assert!(late(&wide) < late(&[60.0]));
    for k in 1..wide.len() {
        let mut borders = wide;
        borders[k] = borders[k - 1] + 80.0;
        let narrow = late(&borders);
        assert!(narrow > late(&wide), "{k}: {narrow}");
        assert_eq!(narrow, late(&borders[k - 1..=k]), "{k}");
    }
}

#[test]
fn a_lane_beside_others_hears_the_whole_sound() {
    let places = [Place::Alike(vec![vec![0], vec![1], vec![]])];
    let plan = Plan::of(&places, &seated(&[0, 0]), 0);
    let hears = plan.nodes.iter().flat_map(|node| &node.takes);
    assert!(hears.clone().count() == 2 && hears.clone().all(|tap| tap.gain == 1.0));
    let gives: f32 = plan.gives.iter().map(|tap| tap.gain).sum();
    assert!(plan.gives.len() == 3 && (gives - 1.0).abs() < 1e-6);
}
