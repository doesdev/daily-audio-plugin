//! A chain changed while it plays: whatever is moved, put in or taken
//! out, nothing jumps, and what is left is what a chain made that way
//! from the start would play.

use kit_chain::plan::Place::{Alike, Parted, Step};
use kit_chain::plan::{Gives, Joint, Place, Plan, SEATS, Seated};
use kit_chain::stage::{Change, Ends, Plays, Post, Ring, Seat, Song, Stage, Who, warm};
use kit_chain::turns::{Edit, Turn, Waits};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;
const QUIET: [f32; BLOCK] = [0.0; BLOCK];
const NO_KEYS: [Option<Joint>; SEATS] = [None; SEATS];
const SILENT: [Gives; SEATS] = [Gives::Nothing; SEATS];
const WHOLE: [usize; SEATS] = [0; SEATS];
const BACK: usize = 96_000;
const WAITS: Waits = Waits {
    enter: 4800,
    settle: 48_000,
};

// Each does something to the sound that depends on what is before it,
// waits, and remembers.
#[derive(Clone)]
struct Player {
    kept: VecDeque<[f32; 2]>,
    drive: f32,
    // A one pole low-pass this slow, and where it is.
    go: f32,
    low: [f32; 2],
}

impl Player {
    fn new(late: usize, drive: f32, go: f32) -> Self {
        Self {
            kept: VecDeque::from(vec![[0.0; 2]; late]),
            drive,
            go,
            low: [0.0; 2],
        }
    }
}

impl Plays for Player {
    fn play(&mut self, [l, r]: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        for (l, r) in l.iter_mut().zip(r) {
            for (x, low) in [&mut *l, &mut *r].into_iter().zip(&mut self.low) {
                *low += (*x - *low) * self.go;
                *x = match self.drive == 0.0 {
                    true => *low,
                    false => (*low * self.drive).tanh() / self.drive.tanh(),
                };
            }
            self.kept.push_back([*l, *r]);
            [*l, *r] = self.kept.pop_front().unwrap_or_default();
        }
    }
}

// Who is in the seats: as late as they are, and as they would be new.
fn cast(seat: usize) -> Player {
    match seat {
        0 => Player::new(64, 4.0, 1.0),
        1 => Player::new(0, 0.0, 0.05),
        2 => Player::new(200, 1.5, 0.3),
        3 => Player::new(17, 0.0, 0.01),
        _ => Player::new(5, 2.0, 0.5),
    }
}

fn lates(also: &[(usize, usize)]) -> [Option<usize>; SEATS] {
    let mut lates = std::array::from_fn(|seat| (seat < 5).then(|| cast(seat).kept.len()));
    also.iter()
        .for_each(|(seat, late)| lates[*seat] = Some(*late));
    lates
}

fn seat(player: Player) -> Seat {
    Seat::new(Who::Plays(Box::new(player)), BACK, BLOCK)
}

struct Set {
    stage: Stage,
    post: Post,
    plan: Plan,
    rings: Vec<Option<Arc<Ring>>>,
    heard: Vec<f32>,
}

fn tone(i: usize) -> f32 {
    // Eleven turns of it in 4800 samples, however far into the song.
    0.6 * ((i % 4800) as f32 * 110.0 / RATE * std::f32::consts::TAU).sin()
}

impl Set {
    fn of(places: &[Place], told: usize) -> Self {
        let lates = lates(&[]);
        let seated = std::array::from_fn(|seat| Seated {
            late: lates[seat],
            ..Seated::default()
        });
        let plan = Plan::of(places, &seated, told);
        let mut set = Self {
            stage: Stage::new(RATE, BLOCK, BACK),
            post: Post::default(),
            plan: Plan::default(),
            rings: (0..SEATS).map(|_| None).collect(),
            heard: Vec::new(),
        };
        let comes = plan.nodes.iter().map(|node| node.seat).collect();
        let seats = plan
            .nodes
            .iter()
            .map(|node| (node.seat, seat(cast(node.seat))))
            .collect();
        let turn = Turn {
            plan,
            comes,
            goes: Vec::new(),
            then: 0,
        };
        set.turn(turn, seats);
        set.play(24_000);
        set
    }

    fn play(&mut self, n: usize) {
        for _ in 0..n.div_ceil(BLOCK) {
            let at = self.heard.len();
            let mut l: Vec<f32> = (0..BLOCK).map(|i| tone(at + i)).collect();
            let mut r = l.clone();
            self.stage
                .play(&self.post, [&mut l, &mut r], [&QUIET; 2], &Song::default());
            self.heard.extend(l);
        }
    }

    // Makes `turn`, with `seats` for those who come, and waits as long
    // as it says. Nobody goes who is still in the plan.
    fn turn(&mut self, turn: Turn, mut seats: Vec<(usize, Seat)>) {
        for (seat, who) in &seats {
            self.rings[*seat] = Some(who.went[0].clone());
        }
        let mut all = Vec::new();
        for seat in &turn.comes {
            let which = seats.iter().position(|(s, _)| s == seat).expect("someone");
            let (seat, who) = seats.remove(which);
            all.push((seat, Some(who)));
        }
        for seat in &turn.goes {
            assert!(turn.plan.nodes.iter().all(|node| node.seat != *seat));
            all.push((*seat, None));
        }
        self.plan = turn.plan.clone();
        self.post.send(Box::new(Change {
            plan: turn.plan,
            seats: all,
            at_once: false,
        }));
        let back = (0..200).find_map(|_| {
            self.play(BLOCK);
            self.post.take()
        });
        let back = back.expect("it is made and given back");
        for (seat, who) in &back.seats {
            assert_eq!(who.is_some(), turn.goes.contains(seat), "seat {seat}");
        }
        self.play(turn.then);
    }

    // To `places`, with understudies or without. How many turns it took
    // and who changed places.
    fn edit(&mut self, places: &[Place], understudies: bool) -> (usize, Vec<usize>) {
        let now = self.plan.clone();
        let lates = lates(&[]);
        let edit = Edit::of(&now, places, &lates, &NO_KEYS, &SILENT, &WHOLE);
        let mut moved = edit.moved.clone();
        let stand_ins: Vec<(usize, usize)> = match understudies {
            true => moved.iter().map(|seat| (*seat, seat + 10)).collect(),
            false => Vec::new(),
        };
        let turns = edit.turns(&stand_ins, WAITS);
        let count = turns.len();
        for turn in turns {
            // Whoever comes has heard the last second and a half.
            let mut comes: Vec<(usize, Seat)> = turn
                .comes
                .iter()
                .map(|who| (*who, seat(cast(if *who >= 10 { who - 10 } else { *who }))))
                .collect();
            let input = self.stage.input();
            let to = self.post.at();
            let ring = |joint: Joint| match joint {
                Joint::In => Some(&*input),
                Joint::Key => None,
                Joint::After(seat) | Joint::Lane(seat, _) => self.rings[seat].as_deref(),
            };
            let from = to.saturating_sub(72_000);
            let score = self.stage.score();
            warm(
                &turn.plan,
                &mut comes,
                ring,
                |_| Some(&*score),
                (from, to),
                BLOCK,
                &Song::default(),
            );
            self.turn(turn, comes);
        }
        moved.sort();
        (count, moved)
    }

    // The most the sound goes in one sample, since `from`.
    fn steepest(&self, from: usize) -> f32 {
        let steps = self.heard[from..].windows(2).map(|w| (w[1] - w[0]).abs());
        steps.fold(0.0, f32::max)
    }
}

type Case = (&'static str, Vec<Place>, Vec<Place>, &'static [usize]);

fn edits() -> Vec<Case> {
    vec![
        (
            "one put in at the end",
            vec![Step(0)],
            vec![Step(0), Step(1)],
            &[],
        ),
        (
            "one put in first",
            vec![Step(0)],
            vec![Step(1), Step(0)],
            &[],
        ),
        (
            "one taken out",
            vec![Step(0), Step(1), Step(2)],
            vec![Step(0), Step(2)],
            &[],
        ),
        (
            "a late one taken out before another",
            vec![Step(2), Step(0)],
            vec![Step(0)],
            &[],
        ),
        (
            "one for another",
            vec![Step(0), Step(1), Step(3)],
            vec![Step(0), Step(4), Step(3)],
            // It is a little later, so the one after it is too.
            &[3],
        ),
        (
            "two that change places",
            vec![Step(0), Step(1), Step(3)],
            vec![Step(1), Step(0), Step(3)],
            &[1],
        ),
        (
            "the last put first",
            vec![Step(0), Step(1), Step(2)],
            vec![Step(2), Step(0), Step(1)],
            // The two after it now hear the song later.
            &[0, 1, 2],
        ),
        (
            "one put in a lane",
            vec![Step(0), Step(3)],
            vec![Alike(vec![vec![0], vec![]]), Step(3)],
            &[],
        ),
        ("everything cleared", vec![Step(0), Step(1)], vec![], &[]),
    ]
}

// Late enough that nothing here is later.
const TOLD: usize = 400;

#[test]
fn a_chain_changed_as_it_plays_makes_no_jump_and_ends_as_one_made_so() {
    for (what, from, to, moved) in edits() {
        let mut set = Set::of(&from, TOLD);
        let before = set.steepest(12_000);
        let started = set.heard.len();
        let (turns, who) = set.edit(&to, true);
        assert_eq!(who, moved, "{what}");
        set.play(24_000);
        let after = set.heard.len() - 12_000;
        let most = before.max(set.steepest(after));
        // The most a fade of 20 ms adds to the steeper of the two is
        // the whole of how far apart they can be, over as long.
        let steepest = set.steepest(started);
        println!("{what}: {turns} turns, {steepest:.4} against {most:.4}");
        assert!(
            steepest < most + 1.5 / 960.0,
            "{what}: {steepest} over {most}"
        );

        let fresh = Set::of(&to, TOLD);
        assert_eq!(set.plan.late, TOLD, "{what}");
        // The tone comes round every 4800 samples.
        let at = (after + 6000) / 4800 * 4800;
        for i in 0..4000 {
            let (x, y) = (set.heard[at + i], fresh.heard[14_400 + i]);
            assert!((x - y).abs() < 1e-5, "{what}, {i}: {x} and {y}");
        }
    }
}

#[test]
fn an_understudy_that_has_heard_what_went_before_is_the_real_one() {
    // The new order is heard from the second turn on, and is already
    // what it will be when the real ones are back.
    let mut set = Set::of(&[Step(0), Step(1), Step(3)], TOLD);
    let started = set.heard.len();
    set.edit(&[Step(1), Step(0), Step(3)], true);
    let changed = started + BLOCK * 4 + 960 + WAITS.enter + TOLD + 960 + 600;
    let (first, last) = (changed.div_ceil(4800) * 4800, set.heard.len() / 4800 * 4800);
    for i in 0..4000 {
        let (x, y) = (set.heard[first + i], set.heard[last - 4800 + i]);
        assert!((x - y).abs() < 1e-3, "{i}: {x} and {y}");
    }
}

#[test]
fn one_that_cannot_be_copied_fades_out_and_in_and_does_not_click() {
    let mut set = Set::of(&[Step(0), Step(1), Step(3)], TOLD);
    let before = set.steepest(12_000);
    let started = set.heard.len();
    let (turns, _) = set.edit(&[Step(1), Step(0), Step(3)], false);
    assert_eq!(turns, 3);
    let steepest = set.steepest(started);
    assert!(steepest < before + 1.5 / 960.0, "{steepest} over {before}");
    // For no longer than it takes: what is in the way of the sound,
    // and the fades.
    let quiet = set.heard[started..].iter().filter(|x| x.abs() < 1e-6);
    let quiet = quiet.count();
    assert!(quiet > 1000 && quiet < TOLD + WAITS.enter + 2000, "{quiet}");
}

#[test]
fn a_chain_held_later_than_it_need_be_makes_room_before_it_is_later() {
    // The late one is taken out, and the next kept as late as it was.
    // Put another in after that, and there is room for it.
    let mut set = Set::of(&[Step(2), Step(1)], 0);
    assert_eq!(set.plan.late, 200);
    set.edit(&[Step(1)], true);
    assert_eq!(set.plan.arrives[1], 200);
    let (_, moved) = set.edit(&[Step(1), Step(0)], true);
    assert_eq!(moved, [1]);
    assert_eq!(set.plan.late, 200);
    // One there is no room for says so.
    let lates = lates(&[]);
    let places = [Step(1), Step(0), Step(2)];
    assert_eq!(
        Edit::of(&set.plan, &places, &lates, &NO_KEYS, &SILENT, &WHOLE).late(),
        264
    );
}

#[test]
fn what_parts_the_sound_comes_and_goes_as_a_step_does() {
    use kit_chain::parts::{Kind, Parter};
    let parter = Parter::new(RATE, Kind::MidSide);
    let lates = lates(&[(20, parter.late())]);
    let mut set = Set::of(&[Step(0), Step(1)], TOLD);
    let started = set.heard.len();
    let before = set.steepest(12_000);
    let now = set.plan.clone();
    let places = [Step(0), Parted(20, vec![vec![1], vec![]])];
    let edit = Edit::of(&now, &places, &lates, &NO_KEYS, &SILENT, &WHOLE);
    assert!(edit.moved.is_empty());
    let parts = Seat::new(
        Who::Parts(Box::new(parter), Arc::new(Ends::new(Kind::MidSide))),
        BACK,
        BLOCK,
    );
    let mut comes = vec![(20, parts)];
    for turn in edit.turns(&[], WAITS) {
        let seats = if turn.comes.is_empty() {
            Vec::new()
        } else {
            std::mem::take(&mut comes)
        };
        set.turn(turn, seats);
    }
    set.play(4800);
    assert!(set.steepest(started) < before + 1.5 / 960.0);
}
