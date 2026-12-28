//! What is played to a chain, as each plugin in it hears it: at the
//! moment the sound of the same moment comes to it, once each, and
//! with nothing left hanging whatever is done to the chain.

use kit::Event;
use kit_chain::notes::{AT_ONCE, Down, Ears, Score, Scores, Voice};
use kit_chain::plan::{Gives, Place, Plan, SEATS, SOURCES, Seated, Source};
use kit_chain::stage::{Change, Plays, Post, Seat, Song, Stage, Who, warm};
use kit_chain::worn::{Levers, Wear, Worn};
use std::sync::{Arc, Mutex};

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;
const BACK: usize = 96_000;

const fn on(key: u8) -> [u8; 3] {
    [0x90, key, 100]
}

const fn off(key: u8) -> [u8; 3] {
    [0x80, key, 64]
}

fn at(offset: u32, data: [u8; 3]) -> Event {
    Event { offset, data }
}

// What one plugin was told, by the sample it was told it at.
#[derive(Default)]
struct Heard {
    at: usize,
    all: Vec<(usize, [u8; 3])>,
    hushed: Vec<usize>,
}

impl Heard {
    // What would still sound.
    fn down(&self) -> Down {
        let last = self.hushed.last().copied().unwrap_or(0);
        let mut down = Down::default();
        let since = self.all.iter().filter(|(at, _)| *at >= last);
        since.for_each(|(_, data)| down.follow(*data));
        down
    }
}

struct Ear(Arc<Mutex<Heard>>);

impl Plays for Ear {
    fn hear(&mut self, notes: &[Event], hush: bool) {
        let mut heard = self.0.lock().unwrap();
        let at = heard.at;
        if hush {
            heard.hushed.push(at);
        }
        let notes = notes.iter().map(|e| (at + e.offset as usize, e.data));
        heard.all.extend(notes);
    }

    fn play(&mut self, sound: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        self.0.lock().unwrap().at += sound[0].len();
    }
}

struct Set {
    stage: Stage,
    post: Post,
    at: usize,
}

// Those in these seats are this late.
fn plan(seats: &[usize], lates: &[usize], told: usize) -> Plan {
    let places: Vec<Place> = seats.iter().map(|seat| Place::Step(*seat)).collect();
    let seated: [Seated; SEATS] = std::array::from_fn(|seat| Seated {
        late: lates.get(seat).copied(),
        ..Seated::default()
    });
    Plan::of(&places, &seated, told)
}

// One that starts to listen at the sample `at`.
fn ear(at: usize) -> (Arc<Mutex<Heard>>, Seat) {
    let heard = Arc::new(Mutex::new(Heard {
        at,
        ..Heard::default()
    }));
    let seat = Seat::new(Who::Plays(Box::new(Ear(heard.clone()))), BACK, BLOCK);
    (heard, seat)
}

impl Set {
    fn new() -> Self {
        Self {
            stage: Stage::new(RATE, BLOCK, BACK),
            post: Post::default(),
            at: 0,
        }
    }

    // Plays up to the sample `to`, with what is played by when it is.
    fn play(&mut self, to: usize, notes: &[(usize, [u8; 3])]) {
        while self.at < to {
            let now = self.at..self.at + BLOCK;
            let events: Vec<Event> = notes
                .iter()
                .filter(|(when, _)| now.contains(when))
                .map(|(when, data)| at((when - now.start) as u32, *data))
                .collect();
            let (mut l, mut r, key) = ([0.0; BLOCK], [0.0; BLOCK], [0.0; BLOCK]);
            self.stage.hear(&events);
            let sound = [&mut l[..], &mut r[..]];
            self.stage
                .play(&self.post, sound, [&key, &key], &Song::default());
            self.at = now.end;
        }
    }

    fn change(&mut self, plan: Plan, seats: Vec<(usize, Option<Seat>)>) {
        let change = Change {
            plan,
            seats,
            at_once: false,
        };
        drop(self.post.take());
        assert!(self.post.send(Box::new(change)).is_none());
    }
}

#[test]
fn a_note_comes_to_each_plugin_with_the_sound_it_was_played_with() {
    let mut set = Set::new();
    let ((first, a), (second, b), (third, c)) = (ear(0), ear(0), ear(0));
    let lates = [37, 200, 0];
    set.stage
        .put(plan(&[0, 1, 2], &lates, 0), vec![(0, a), (1, b), (2, c)]);
    let played = [(5, on(60)), (70, on(64)), (70, off(60)), (640, off(64))];
    set.play(2048, &played);
    for (heard, late) in [(first, 0), (second, 37), (third, 237)] {
        let wanted = played.map(|(at, data)| (at + late, data));
        assert_eq!(heard.lock().unwrap().all, wanted);
    }
}

#[test]
fn one_that_is_made_to_wait_longer_hears_nothing_twice_and_misses_nothing() {
    // Every eight samples something, and the waits changed back and
    // forth under it.
    let played: Vec<(usize, [u8; 3])> = (0..1000)
        .map(|k| (k * 8, if k % 2 == 0 { on(60) } else { off(60) }))
        .collect();
    let mut set = Set::new();
    let ((_, a), (heard, b)) = (ear(0), ear(0));
    set.stage
        .put(plan(&[0, 1], &[0, 0], 0), vec![(0, a), (1, b)]);
    for (k, late) in [300, 10, 700, 0].into_iter().enumerate() {
        set.play(1920 * (k + 1), &played);
        set.change(plan(&[0, 1], &[late, 0], 0), Vec::new());
    }
    set.play(12_000, &played);
    let heard = heard.lock().unwrap();
    let data: Vec<_> = heard.all.iter().map(|(_, data)| *data).collect();
    let wanted: Vec<_> = played.iter().map(|(_, data)| *data).collect();
    assert!(data == wanted, "{} of {}", data.len(), wanted.len());
    assert!(heard.all.is_sorted_by_key(|(at, _)| *at));
    assert!(heard.down().is_none() && heard.hushed.is_empty());
}

#[test]
fn whoever_comes_in_is_told_which_keys_are_down_and_where_everything_stands() {
    let played = [
        (0, [0xC1, 7, 0]),
        (10, [0xB1, 7, 90]),
        (20, [0xB1, 7, 80]),
        (30, [0xE1, 0, 96]),
        (40, [0x91, 60, 100]),
        (50, [0x91, 64, 30]),
        (60, [0x81, 60, 0]),
        (5000, [0x81, 64, 0]),
    ];
    let stands = [[0xC1, 7, 0], [0xB1, 7, 80], [0xE1, 0, 96], [0x91, 64, 30]];
    // Put in as it plays, with nothing heard before.
    let mut set = Set::new();
    set.play(1024, &played);
    let (heard, new) = ear(1024);
    set.change(plan(&[0], &[0], 0), vec![(0, Some(new))]);
    set.play(6400, &played);
    let told: Vec<_> = stands.map(|data| (1024, data)).into();
    let after = [(5000, [0x81, 64, 0])];
    assert_eq!(heard.lock().unwrap().all, [&told[..], &after].concat());

    // And one that first hears what has been, from the middle of it, as
    // late as it will be.
    let (heard, new) = ear(45);
    let late = plan(&[1, 0], &[0, 25], 0);
    let mut comes = vec![(0, new)];
    let (input, score) = (set.stage.input(), set.stage.score());
    let ring = |_| Some(&*input);
    let song = Song::default();
    let host = |_| Some(&*score);
    warm(&late, &mut comes, ring, host, (45, 2048), BLOCK, &song);
    let wanted = [
        (45, [0xC1, 7, 0]),
        (45, [0xB1, 7, 90]),
        (45, [0xB1, 7, 80]),
        (55, [0xE1, 0, 96]),
        (65, [0x91, 60, 100]),
        (75, [0x91, 64, 30]),
        (85, [0x81, 60, 0]),
    ];
    // How it stood twenty samples in, and then what came after.
    assert_eq!(heard.lock().unwrap().all, wanted);
}

#[test]
fn a_reset_lets_go_of_every_key_and_what_was_on_its_way_never_comes() {
    let mut set = Set::new();
    let ((_, a), (heard, b)) = (ear(0), ear(0));
    set.stage
        .put(plan(&[0, 1], &[500, 0], 0), vec![(0, a), (1, b)]);
    // One is down where the second is, and one is still on its way.
    set.play(1024, &[(10, on(60)), (1000, on(72))]);
    set.stage.reset();
    set.play(4096, &[(2000, on(40)), (2100, off(40))]);
    let all = [(510, on(60)), (2500, on(40)), (2600, off(40))];
    {
        let heard = heard.lock().unwrap();
        assert_eq!(heard.all, all);
        assert_eq!(heard.hushed, [1024]);
        assert!(heard.down().is_none());
    }

    // Nor is any of it down for whoever comes in after.
    let (heard, new) = ear(4096);
    let (seats, lates) = ([0, 1, 2], [500, 0, 0]);
    set.change(plan(&seats, &lates, 0), vec![(2, Some(new))]);
    set.play(8192, &[]);
    assert_eq!(heard.lock().unwrap().down(), Down::default());
}

#[test]
fn a_step_that_is_told_no_notes_lets_go_of_what_it_had() {
    let levers = Arc::new(Levers::new(Wear::default()));
    let (heard, _) = ear(0);
    let mut worn = Worn::new(RATE, Box::new(Ear(heard.clone())), 0, levers.clone(), BLOCK);
    let mut turn = |notes: bool, played: &[Event]| {
        levers.set(Wear {
            notes,
            ..Wear::default()
        });
        worn.hear(played, false);
        let (mut l, mut r, key) = ([0.0; BLOCK], [0.0; BLOCK], [0.0; BLOCK]);
        worn.play([&mut l, &mut r], [&key, &key], &Song::default());
    };
    turn(true, &[at(3, on(60))]);
    turn(false, &[at(3, on(64))]);
    turn(false, &[at(3, on(65))]);
    turn(true, &[at(3, on(67))]);
    turn(true, &[]);
    let heard = heard.lock().unwrap();
    assert_eq!(heard.all, [(3, on(60)), (3 * BLOCK + 3, on(67))]);
    assert_eq!(heard.hushed, [BLOCK], "once, when it was turned off");
}

#[test]
fn everything_down_is_let_go_of_once_and_so_are_the_pedals() {
    let mut down = Down::default();
    for data in [
        [0x90, 60, 1],
        [0x93, 127, 1],
        [0x93, 0, 1],
        [0x90, 61, 1],
        // As a note struck with no force, and as one let go of.
        [0x90, 61, 0],
        [0xB3, 64, 127],
        [0xB3, 66, 127],
        [0xB3, 66, 0],
    ] {
        down.follow(data);
    }
    let mut said = Vec::new();
    down.let_go(|data| said.push(data));
    let wanted = [
        [0x80, 60, 64],
        [0x83, 0, 64],
        [0x83, 127, 64],
        [0xB3, 64, 0],
    ];
    assert_eq!(said, wanted);
    assert!(down.is_none());

    // A word to the whole channel is spelled out, for a plugin that does
    // not know it.
    down.follow(on(60));
    down.follow([0x91, 62, 9]);
    let mut said = Vec::new();
    for all_off in [120, 123, 127] {
        down.spell_out([0xB0, all_off, 0], |data| said.push(data));
    }
    down.spell_out([0xB0, 121, 0], |_| panic!("that is only the controllers"));
    assert_eq!(said, [off(60); 3]);
    down.follow([0xB0, 123, 0]);
    down.follow([0xB1, 120, 0]);
    assert!(down.is_none());
}

#[test]
fn how_things_stand_is_known_however_long_ago_they_were_put_so() {
    let score = Score::new();
    score.write(1, on(60));
    score.write(2, [0xB0, 7, 33]);
    // A wheel that has been turned for a minute.
    let wheel = |k: usize| [0xB0, 1, (k % 128) as u8];
    let last = 60_000;
    (0..last).for_each(|k| score.write(3 + k * 48, wheel(k)));
    let from = 3 + (last - 10) * 48;
    let all = score.between(from, from + 2 * 48);
    let stands = [wheel(last - 11), [0xB0, 7, 33], on(60)];
    let wanted: Vec<Event> = stands.map(|data| at(0, data)).into();
    let after = [at(0, wheel(last - 10)), at(48, wheel(last - 9))];
    assert_eq!(all, [&wanted[..], &after].concat());
}

#[test]
fn more_than_a_block_has_room_for_is_told_in_the_next() {
    let score = Score::new();
    let many = AT_ONCE + 100;
    let mut ears = Ears::new();
    let one = only(&score);
    assert_eq!(ears.read(&one, 0, BLOCK, 0), (&[][..], false));
    (0..many).for_each(|k| score.write(70, [0xB0, 1, (k % 128) as u8]));
    let (first, _) = ears.read(&one, BLOCK, BLOCK, 0);
    assert_eq!(first.len(), AT_ONCE);
    assert!(first.iter().all(|e| e.offset == 6));
    let (rest, _) = ears.read(&one, 2 * BLOCK, BLOCK, 0);
    assert_eq!(rest.len(), 100);
    assert!(rest.iter().all(|e| e.offset == 0), "at once");

    // So far behind that some is gone: it is told how things now stand,
    // lets go of what is not down any more and keeps what still is.
    for data in [on(50), on(51)] {
        score.write(200, data);
    }
    let (told, _) = ears.read(&one, 3 * BLOCK, BLOCK, 0);
    assert_eq!(told, [at(8, on(50)), at(8, on(51))]);
    for data in [off(51), on(52)] {
        score.write(200, data);
    }
    (0..5000).for_each(|_| score.write(200, [0xB0, 1, 9]));
    let (told, hush) = ears.read(&one, 4 * BLOCK, BLOCK, 0);
    assert!(!hush);
    let wanted = [[0xB0, 1, 9], on(52), off(51)];
    assert_eq!(told, wanted.map(|data| at(0, data)));
}

fn only(score: &Score) -> Scores<'_> {
    let mut all = [None; SOURCES];
    all[0] = Some(score);
    all
}

// ---- Notes that a plugin in the chain plays

// It plays the notes that are played to it, some way up, and keeps count of what
// it heard as any other does.
struct Higher(Arc<Mutex<Heard>>, u8, Vec<Event>);

impl Plays for Higher {
    fn hear(&mut self, notes: &[Event], hush: bool) {
        self.2.clear();
        self.2.extend(notes);
        Ear(self.0.clone()).hear(notes, hush);
    }

    fn play(&mut self, sound: [&mut [f32]; 2], key: [&[f32]; 2], song: &Song) {
        Ear(self.0.clone()).play(sound, key, song);
    }

    fn said(&self, tell: &mut dyn FnMut(u32, [u8; 3])) {
        let notes = self.2.iter().filter(|one| one.data[0] < 0xA0);
        for Event { offset, data } in notes {
            tell(*offset, [data[0], data[1] + self.1, data[2]]);
        }
    }
}

fn higher(at: usize, up: u8) -> (Arc<Mutex<Heard>>, Seat) {
    let (heard, _) = ear(at);
    let plays = Higher(heard.clone(), up, Vec::with_capacity(AT_ONCE));
    let seat = Seat::new(Who::Plays(Box::new(plays)), BACK, BLOCK);
    (heard, seat.that_plays(0))
}

fn giving(places: &[Place], lates: &[usize], gives: &[(usize, Gives)]) -> Plan {
    let seated: [Seated; SEATS] = std::array::from_fn(|seat| Seated {
        late: lates.get(seat).copied(),
        gives: gives
            .iter()
            .find(|(has, _)| *has == seat)
            .map_or(Gives::Nothing, |(_, gives)| *gives),
        ..Seated::default()
    });
    Plan::of(places, &seated, 0)
}

#[test]
fn notes_a_plugin_plays_come_to_those_after_it_with_the_sound_they_belong_to() {
    let row = [0, 1, 2].map(Place::Step);
    let played = [(5, on(60)), (70, off(60)), (640, on(64)), (641, off(64))];
    let up = |by: u8| played.map(|(at, [status, key, hard])| (at, [status, key + by, hard]));
    let both = |some: &[(usize, [u8; 3])], by: u8| {
        let pairs = some.iter().zip(up(by));
        pairs.flat_map(|(a, b)| [*a, b]).collect::<Vec<_>>()
    };
    use Gives::*;
    // What the first gives and the second, and what the last then hears.
    for (first, second, wanted) in [
        (Nothing, Nothing, played.to_vec()),
        (Too, Nothing, both(&played, 12)),
        (Instead, Nothing, up(12).to_vec()),
        (Instead, Instead, up(17).to_vec()),
        (Nothing, Instead, up(5).to_vec()),
    ] {
        let mut set = Set::new();
        let ((_, a), (_, b), (heard, c)) = (higher(0, 12), higher(0, 5), ear(0));
        let plan = giving(&row, &[37, 200, 0], &[(0, first), (1, second)]);
        set.stage.put(plan, vec![(0, a), (1, b), (2, c)]);
        set.play(2048, &played);
        let wanted: Vec<_> = wanted.into_iter().map(|(at, n)| (at + 237, n)).collect();
        assert_eq!(heard.lock().unwrap().all, wanted, "{first:?} {second:?}");
    }
}

#[test]
fn what_one_plays_is_as_late_as_it_is_and_never_sooner_than_what_it_played_before() {
    let mut voice = Voice::new(30);
    voice.play(100, 10, on(60));
    voice.play(100, 70, on(61));
    voice.play(400, 10, off(60));
    let said = |voice: &Voice| {
        let all = voice.score.between(0, 10_000);
        all.iter().map(|e| (e.offset, e.data)).collect::<Vec<_>>()
    };
    let wanted = [(60, on(60)), (60, on(61)), (360, off(60))];
    assert_eq!(said(&voice), wanted);
    voice.let_go();
    voice.let_go();
    assert_eq!(said(&voice)[3..], [(360, off(61))], "once");
}

#[test]
fn a_lane_has_the_notes_made_in_it_and_whoever_comes_after_has_those_of_all() {
    use Source::*;
    let lanes = vec![vec![0, 1], vec![2], vec![]];
    let hears = |plan: &Plan, seat: usize| {
        let node = plan.nodes.iter().find(|node| node.seat == seat);
        node.unwrap().hears.clone()
    };
    let places = [Place::Alike(lanes), Place::Step(3)];
    for (gives, second, last) in [
        (Gives::Nothing, vec![Host], vec![Host]),
        (Gives::Too, vec![Host, Seat(0)], vec![Host, Seat(0)]),
        (Gives::Instead, vec![Seat(0)], vec![Seat(0), Host]),
    ] {
        let plan = giving(&places, &[0; 4], &[(0, gives)]);
        assert_eq!(hears(&plan, 1), second, "{gives:?}");
        assert_eq!(hears(&plan, 2), [Host], "the lane beside it: {gives:?}");
        assert_eq!(hears(&plan, 3), last, "{gives:?}");
    }
    // Where there are more than one can hear, the furthest off go.
    let row: Vec<Place> = (0..12).map(Place::Step).collect();
    let gives: Vec<_> = (0..11).map(|seat| (seat, Gives::Too)).collect();
    let plan = giving(&row, &[0; 12], &gives);
    let wanted: Vec<Source> = [Host].into_iter().chain((4..11).map(Seat)).collect();
    assert_eq!(hears(&plan, 11), wanted);
}

#[test]
fn a_key_that_whoever_is_heard_next_has_down_too_stays_down() {
    let row = [0, 1].map(Place::Step);
    let gives = |gives| giving(&row, &[0, 0], &[(0, gives)]);
    // It plays the very notes it hears, and then others. What was bent is
    // straight again either way: it bends nothing.
    let (bent, straight) = ([0xE0, 0, 70], [0xE0, 0, 64]);
    for (up, wanted) in [(0, vec![straight]), (12, vec![on(72), off(60), straight])] {
        let mut set = Set::new();
        let ((_, a), (heard, b)) = (higher(0, up), ear(0));
        set.stage.put(gives(Gives::Nothing), vec![(0, a), (1, b)]);
        set.play(1024, &[(9, bent), (10, on(60))]);
        set.change(gives(Gives::Instead), Vec::new());
        set.play(2048, &[]);
        let all = heard.lock().unwrap().all.clone();
        let wanted: Vec<_> = wanted.into_iter().map(|data| (1024, data)).collect();
        assert_eq!(all[2..], wanted, "{up}");
        // And nothing it held is left down once it is heard no more.
        set.change(gives(Gives::Nothing), Vec::new());
        set.play(3072, &[(2100, off(60))]);
        assert!(heard.lock().unwrap().down().is_none(), "{up}");
    }
}

#[test]
fn a_reset_lets_go_of_what_a_plugin_in_the_chain_had_down() {
    let row = [0, 1].map(Place::Step);
    let mut set = Set::new();
    let ((_, a), (heard, b)) = (higher(0, 12), ear(0));
    let plan = giving(&row, &[0, 0], &[(0, Gives::Instead)]);
    set.stage.put(plan.clone(), vec![(0, a), (1, b)]);
    set.play(1024, &[(10, on(60))]);
    set.stage.reset();
    set.play(2048, &[]);
    assert_eq!(heard.lock().unwrap().all, [(10, on(72))]);
    assert_eq!(heard.lock().unwrap().hushed, [1024]);
    let (heard, new) = ear(2048);
    set.change(plan, vec![(1, Some(new))]);
    set.play(3072, &[]);
    assert!(heard.lock().unwrap().down().is_none(), "nor for a newcomer");
}

#[test]
fn hearing_notes_makes_and_frees_nothing_even_for_one_who_has_just_come() {
    let mut set = Set::new();
    struct Pipes(u32);
    impl Plays for Pipes {
        fn play(&mut self, _: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
            self.0 += 1;
        }
        fn said(&self, tell: &mut dyn FnMut(u32, [u8; 3])) {
            let key = 60 + (self.0 % 12) as u8;
            (0..32).for_each(|k| tell(k, if k % 2 == 0 { on(key) } else { off(key) }));
        }
    }
    let piper = || Seat::new(Who::Plays(Box::new(Pipes(0))), BACK, BLOCK).that_plays(0);
    struct Counts(usize);
    impl Plays for Counts {
        fn hear(&mut self, notes: &[Event], _: bool) {
            self.0 += notes.len();
        }
        fn play(&mut self, _: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {}
    }
    let new = || Seat::new(Who::Plays(Box::new(Counts(0))), BACK, BLOCK);
    // One before it plays notes too, and both are heard.
    let plan = |seats: &[usize]| {
        let row: Vec<Place> = [&[5], seats]
            .concat()
            .into_iter()
            .map(Place::Step)
            .collect();
        giving(&row, &[90, 0, 0, 0, 0, 0], &[(5, Gives::Too)])
    };
    set.stage.put(plan(&[0]), vec![(0, new()), (5, piper())]);
    let change = |plan, seats| {
        Box::new(Change {
            plan,
            seats,
            at_once: false,
        })
    };
    let comes = change(plan(&[0, 1]), vec![(1, Some(new()))]);
    assert!(set.post.send(comes).is_none());
    let events: Vec<Event> = (0..64).map(|k| at(k, on(k as u8))).collect();
    let (mut l, mut r, key) = ([0.0; BLOCK], [0.0; BLOCK], [0.0; BLOCK]);
    let count = kit_test::allocations(|| {
        for k in 0..200 {
            set.stage.hear(&events);
            if k == 100 {
                set.stage.reset();
            }
            let sound = [&mut l[..], &mut r[..]];
            set.stage
                .play(&set.post, sound, [&key, &key], &Song::default());
        }
    });
    assert_eq!(count, 0);
}
