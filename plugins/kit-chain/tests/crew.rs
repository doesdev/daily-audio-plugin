//! A chain of plugins held from their own files: laid out, changed as
//! it plays, saved, and opened again, with and without all of them.

mod step;

use kit::Transport;
use kit_chain::crew::{Crew, Shop, Stands};
use kit_chain::layout::{Grip, Hears, Item, Layout, Parted, Split, Step, Which};
use kit_chain::parts::Kind;
use kit_chain::stage::{Post, Song, Stage};
use kit_chain::tripwire::Tripwire;
use kit_chain::worn::Wear;
use kit_dsp::BandMix;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use step::{BAR, BARS, DRIVE, KEYED, LATE, LOOP_END, LOOP_START, LOOPING, SAYS, SLOW};

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;

// A folder of its own for each test, with the plugin in it as one that
// is installed.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("kit-chain-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        let built = kit::built::folder()
            .join("examples")
            .join(kit_hold::file_of("kit-chain-held-step"));
        std::fs::copy(&built, folder.join("Chain Step.clap"))
            .expect("`cargo test -p kit-chain` builds it, with no `--test`");
        let library = kit_hold::Library::open(&folder.join("Chain Step.clap")).unwrap();
        assert!(library.alone());
        Self(folder)
    }

    fn shop(&self) -> Shop {
        Shop {
            folders: vec![self.0.clone()],
            wire: None,
        }
    }
}

impl Drop for Folder {
    // A library that is open cannot be deleted: what is left is in the
    // system's own folder for such things.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn step(key: u32) -> Step {
    Step {
        key,
        which: Which {
            file: "Chain Step".into(),
            id: "dev.kit.chain-step".into(),
            name: "Chain Step".into(),
            maker: "kit".into(),
            version: "0.1.0".into(),
        },
        wear: Wear {
            matched: false,
            ..Wear::default()
        },
        hears: Hears::Track,
        alone: false,
    }
}

fn row(keys: &[u32]) -> Layout {
    Layout {
        items: keys.iter().map(|key| Item::Step(step(*key))).collect(),
        last: 20,
        ..Layout::default()
    }
}

fn tone(i: usize) -> f32 {
    0.4 * ((i % 4800) as f32 * 110.0 / RATE * std::f32::consts::TAU).sin()
}

struct Set {
    crew: Crew,
    post: Arc<Post>,
    stage: Option<Stage>,
    heard: Vec<f32>,
    song: Song,
    restarts: usize,
}

impl Set {
    fn new(shop: Shop) -> Self {
        let post = Arc::new(Post::default());
        let mut set = Self {
            crew: Crew::new(shop, post.clone()),
            post,
            stage: None,
            heard: Vec::new(),
            song: Song::default(),
            restarts: 0,
        };
        set.restart(0);
        set
    }

    fn restart(&mut self, told: usize) {
        let was = self.stage.take();
        self.stage = Some(self.crew.prepare(was, RATE, BLOCK, told));
        self.restarts += 1;
    }

    fn play(&mut self, n: usize) {
        let stage = self.stage.as_mut().unwrap();
        for _ in 0..n.div_ceil(BLOCK) {
            let at = self.heard.len();
            let mut l: Vec<f32> = (0..BLOCK).map(|i| tone(at + i)).collect();
            let mut r = l.clone();
            let key: Vec<f32> = (0..BLOCK).map(|i| 0.1 * tone(3 * (at + i))).collect();
            stage.play(&self.post, [&mut l, &mut r], [&key, &key], &self.song);
            assert_eq!(l, r);
            self.heard.extend(l);
        }
    }

    // Plays on, as a host would, until the chain is what is wanted.
    fn settle(&mut self) {
        let until = Instant::now() + Duration::from_secs(20);
        // Once more after, for whatever only shows itself then.
        for _ in 0..2 {
            loop {
                if let Some(late) = self.crew.pump() {
                    self.restart(late);
                }
                self.play(1600);
                if self.crew.is_done() {
                    break;
                }
                assert!(Instant::now() < until, "it never got there");
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    fn lay(&mut self, layout: Layout) {
        self.crew.lay(layout);
        self.settle();
    }

    fn late(&self) -> usize {
        self.stage.as_ref().unwrap().late()
    }

    // The last of what was heard, from where the tone begins a turn.
    fn last(&mut self) -> Vec<f32> {
        self.play(48_000);
        let at = self.heard.len() / 4800 * 4800 - 4800;
        self.heard[at..at + 4800].to_vec()
    }

    fn steepest(&self, from: usize) -> f32 {
        let steps = self.heard[from..].windows(2).map(|w| (w[1] - w[0]).abs());
        steps.fold(0.0, f32::max)
    }
}

fn off(a: &[f32], b: &[f32]) -> f32 {
    let off = a.iter().zip(b).map(|(x, y)| (x - y).abs());
    off.fold(0.0, f32::max)
}

#[track_caller]
fn near(a: &[f32], b: &[f32], most: f32) {
    let off = off(a, b);
    assert!(off < most, "{off} off");
}

// One unlike the next, so that their order is heard.
fn tuned(set: &mut Set, key: u32) {
    let (drive, slow) = match key {
        1 => (4.0, 0.0),
        2 => (0.0, 0.95),
        _ => (2.0, 0.6),
    };
    set.crew.set(key, DRIVE, drive);
    set.crew.set(key, SLOW, slow);
    set.play(BLOCK);
}

#[test]
fn a_chain_of_held_plugins_is_changed_as_it_plays_with_no_jump() {
    let folder = Folder::new("changed");
    let mut set = Set::new(folder.shop());
    set.lay(row(&[1, 2, 3]));
    assert_eq!(set.crew.stands(1), Some(Stands::Plays));
    assert_eq!(set.crew.stands(9), None);
    (1..=3).for_each(|key| tuned(&mut set, key));
    let before = set.last();

    // As one laid out so from the start, and set the same.
    let fresh = |keys: &[u32]| {
        let mut set = Set::new(folder.shop());
        set.lay(row(keys));
        keys.iter().for_each(|key| tuned(&mut set, *key));
        set.last()
    };
    for keys in [&[2, 1, 3][..], &[2, 3], &[3, 2], &[1, 3, 2], &[1, 2, 3]] {
        let from = set.heard.len();
        let most = set.steepest(from - 4800);
        set.lay(row(keys));
        let last = set.last();
        let most = most.max(set.steepest(set.heard.len() - 4800));
        let steepest = set.steepest(from);
        assert!(
            steepest < most + 1.5 / 960.0,
            "{keys:?}: {steepest} over {most}"
        );
        let off = off(&last, &fresh(keys));
        assert!(off < 1e-4, "{keys:?}: {off}");
    }
    // One was taken out and put back, and was as it had been set.
    assert_eq!(off(&set.last(), &before), 0.0);
    assert_eq!(set.restarts, 1, "nobody was later, so nobody had to wait");
}

#[test]
fn a_chain_that_is_later_waits_for_the_host_and_says_how_late() {
    let folder = Folder::new("later");
    let mut set = Set::new(folder.shop());
    set.lay(row(&[1]));
    assert_eq!(set.late(), 0);
    // One that is set to be later while it plays.
    set.crew.set(1, LATE, 300.0);
    set.play(BLOCK * 4);
    set.settle();
    assert_eq!((set.late(), set.restarts), (300, 2));
    let out = set.last();
    let want: Vec<f32> = (0..4800).map(|i| tone(4800 + i - 300)).collect();
    near(&out, &want, 1e-6);

    // Less late, it is made to wait, and nobody has to start anything.
    set.crew.set(1, LATE, 100.0);
    set.play(BLOCK * 4);
    set.settle();
    assert_eq!((set.late(), set.restarts), (300, 2));
    near(&set.last(), &want, 1e-6);
}

#[test]
fn a_mix_by_band_makes_its_step_wait_as_long_as_it_needs() {
    let folder = Folder::new("bands");
    let mut set = Set::new(folder.shop());
    set.lay(row(&[1]));
    let mut layout = row(&[1]);
    let Item::Step(one) = &mut layout.items[0] else {
        panic!("a step");
    };
    one.wear.mix = BandMix {
        count: 2,
        borders: [4000.0; 5],
        mixes: [0.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    };
    set.crew.set(1, DRIVE, 5.0);
    set.lay(layout);
    set.play(48_000);
    set.settle();
    assert!(set.late() > 0);
    // The tone, and nearly all the drive makes of it, is under the
    // border, where nothing is done to it.
    let late = set.late();
    let want: Vec<f32> = (0..4800).map(|i| tone(4800 + i - late)).collect();
    let off = off(&set.last(), &want);
    assert!(off < 0.02, "{off}");
}

#[test]
fn a_sidechain_hears_the_track_or_any_joint_before_it() {
    let folder = Folder::new("keyed");
    let mut set = Set::new(folder.shop());
    let mut layout = row(&[1, 2]);
    set.lay(layout.clone());
    set.crew.set(1, DRIVE, 6.0);
    set.crew.set(2, KEYED, 1.0);
    let one = |x: f32| (6.0 * x).tanh() / 6.0f32.tanh();
    let track = |i: usize| 0.1 * tone(3 * i);
    let cases: [(Hears, &dyn Fn(usize) -> f32); 3] = [
        (Hears::Track, &track),
        (Hears::In, &tone),
        (Hears::After(1), &|i| one(tone(i))),
    ];
    for (hears, key) in cases {
        let Item::Step(second) = &mut layout.items[1] else {
            panic!("a step");
        };
        second.hears = hears;
        set.lay(layout.clone());
        let want: Vec<f32> = (0..4800).map(|i| one(tone(i)) + key(i)).collect();
        let off = off(&set.last(), &want);
        assert!(off < 1e-5, "{hears:?}: {off}");
    }
}

#[test]
fn splits_solo_and_hands_reach_the_plugins_inside() {
    let folder = Folder::new("split");
    let mut set = Set::new(folder.shop());
    let split = |parted| {
        Item::Split(Split {
            key: 9,
            parted,
            lanes: vec![vec![step(1)], vec![step(2)]],
        })
    };
    let mut layout = row(&[]);
    layout.items = vec![split(Parted::By(Kind::MidSide)), Item::Step(step(3))];
    set.lay(layout.clone());
    set.crew.set(1, DRIVE, 3.0);
    let driven = |x: f32| (3.0 * x).tanh() / 3.0f32.tanh();
    // Both channels are alike, so all of it is the middle.
    let want: Vec<f32> = (0..4800).map(|i| driven(tone(i))).collect();
    near(&set.last(), &want, 1e-5);

    layout.items[0] = split(Parted::Alike);
    set.lay(layout.clone());
    let half: Vec<f32> = (0..4800)
        .map(|i| 0.5 * (driven(tone(i)) + tone(i)))
        .collect();
    near(&set.last(), &half, 1e-5);

    layout.solo = Some(1);
    set.lay(layout.clone());
    near(&set.last(), &want, 1e-5);

    layout.solo = None;
    layout.grips = vec![Grip {
        hand: 4,
        step: 2,
        id: DRIVE,
        from: 1.0,
        to: 9.0,
    }];
    set.song.hands[4] = 0.25;
    set.lay(layout.clone());
    let both: Vec<f32> = (0..4800).map(|i| 0.5 * (2.0 * driven(tone(i)))).collect();
    near(&set.last(), &both, 1e-5);
    set.crew
        .with(2, |held| assert_eq!(held.value(DRIVE), Some(3.0)));
}

#[test]
fn a_held_plugin_is_told_the_loop_and_which_bar_it_is() {
    let folder = Folder::new("song");
    let mut set = Set::new(folder.shop());
    set.lay(row(&[1]));
    let song = Transport {
        playing: true,
        tempo: Some(120.0),
        beats: Some(50.0),
        signature: Some((4, 4)),
        looping: true,
        cycle: Some((32.0, 64.0)),
        ..Transport::default()
    };
    // As the host counts them, or by the signature where it does not.
    for (bar_number, bars) in [(Some(20), 20.0), (None, 12.0)] {
        set.song.at = Transport { bar_number, ..song };
        for (says, want) in [
            (LOOP_START, 32.0),
            (LOOP_END, 64.0),
            (LOOPING, 1.0),
            (BAR, 48.0),
            (BARS, bars),
        ] {
            set.crew.set(1, SAYS, says);
            set.play(BLOCK * 4);
            let heard = set.heard.last().unwrap() * 1000.0;
            assert!((heard - want).abs() < 1e-3, "{says}: {heard} for {want}");
        }
    }
}

#[test]
fn a_project_opens_as_it_was_kept_even_where_a_plugin_is_missing() {
    let folder = Folder::new("kept");
    let mut set = Set::new(folder.shop());
    let mut layout = row(&[1, 2]);
    layout.items.push(Item::Split(Split {
        key: 5,
        parted: Parted::By(Kind::Pitch {
            bands: 2,
            ends: [500.0, 1000.0, 1000.0],
        }),
        lanes: vec![vec![], vec![]],
    }));
    set.lay(layout.clone());
    set.crew.set(1, DRIVE, 5.0);
    set.crew.set(2, SLOW, 0.9);
    let was = set.last();
    let kept = set.crew.save();
    assert_eq!(kept.len(), 2);

    let words = layout.write().to_string();
    assert_eq!(Layout::parse(&words), layout);
    // Before the sound runs, as most hosts do it.
    let post = Arc::new(Post::default());
    let mut crew = Crew::new(folder.shop(), post);
    assert_eq!(crew.open(Layout::parse(&words), kept.clone()), None);
    assert_eq!(crew.save(), kept);
    // While it runs.
    let mut other = Set::new(folder.shop());
    other.lay(row(&[7]));
    if let Some(late) = other.crew.open(Layout::parse(&words), kept.clone()) {
        other.restart(late);
    }
    other.settle();
    assert_eq!(other.late(), set.late());
    near(&other.last(), &was, 1e-5);
    assert_eq!(other.crew.save(), kept);

    // On a machine that has none of them.
    let nowhere = Shop {
        folders: vec![folder.0.join("nowhere")],
        wire: None,
    };
    let mut bare = Set::new(nowhere);
    bare.crew.open(Layout::parse(&words), kept.clone());
    bare.restart(0);
    bare.settle();
    let Some(Stands::Not(why)) = bare.crew.stands(1) else {
        panic!("it is not there");
    };
    assert_eq!(why, "It is not on this computer");
    let late = bare.late();
    let want: Vec<f32> = (0..4800).map(|i| tone(4800 + i - late)).collect();
    near(&bare.last(), &want, 1e-5);
    assert_eq!(bare.crew.save(), kept, "and nothing of it is lost");
}

#[test]
fn a_render_that_follows_a_project_being_opened_is_whole_from_its_first_sample() {
    let folder = Folder::new("render");
    let mut set = Set::new(folder.shop());
    set.lay(row(&[1]));
    set.crew.set(1, DRIVE, 5.0);
    set.play(BLOCK);
    let kept = set.crew.save();

    let mut other = Set::new(folder.shop());
    assert_eq!(other.crew.open(row(&[1]), kept), None);
    other.play(4800);
    let want: Vec<f32> = (0..4800)
        .map(|i| (5.0 * tone(i)).tanh() / 5.0f32.tanh())
        .collect();
    near(&other.heard, &want, 1e-6);
}

#[test]
fn one_whose_name_the_tripwire_kept_opens_resting_until_tried_again() {
    let folder = Folder::new("wire");
    let wires = folder.0.join("wires");
    let shop = || Shop {
        folders: vec![folder.0.clone()],
        wire: Some(Arc::new(Tripwire::new(wires.clone()))),
    };
    let mut set = Set::new(shop());
    set.lay(row(&[1]));
    assert_eq!(set.crew.stands(1), Some(Stands::Plays));
    drop(set);
    // As a host that never came back from it leaves it.
    std::fs::write(wires.join("1-1.wire"), "Chain Step").unwrap();

    let mut set = Set::new(shop());
    set.lay(row(&[1]));
    let stopped = "This stopped the program last time".to_string();
    assert_eq!(set.crew.stands(1), Some(Stands::Not(stopped)));
    set.crew.try_again(1);
    set.settle();
    assert_eq!(set.crew.stands(1), Some(Stands::Plays));
}

#[test]
fn playing_a_chain_of_held_plugins_allocates_nothing() {
    let folder = Folder::new("allocates");
    let mut set = Set::new(folder.shop());
    let mut layout = row(&[1, 2]);
    layout.grips = vec![Grip {
        hand: 0,
        step: 1,
        id: DRIVE,
        from: 0.0,
        to: 9.0,
    }];
    set.lay(layout);
    let (mut l, mut r) = ([0.1; BLOCK], [0.1; BLOCK]);
    let key = [0.0; BLOCK];
    let mut song = Song::default();
    let (stage, post) = (set.stage.as_mut().unwrap(), &set.post);
    let made = kit_test::allocations(|| {
        for k in 0..200 {
            song.hands[0] = k as f32 / 200.0;
            stage.play(post, [&mut l, &mut r], [&key, &key], &song);
        }
    });
    assert_eq!(made, 0);
}

#[test]
fn a_presets_chain_comes_in_as_it_was_saved_with_no_jump_and_goes_out_again() {
    let folder = Folder::new("preset");
    let mut theirs = Set::new(folder.shop());
    let mut preset = row(&[1, 2]);
    preset.solo = Some(2);
    theirs.lay(preset);
    theirs.crew.set(1, DRIVE, 5.0);
    theirs.crew.set(2, SLOW, 0.9);
    theirs.play(BLOCK);
    let (preset, states) = (theirs.crew.layout().clone(), theirs.crew.save());
    let mut bare = preset.clone();
    bare.solo = None;
    theirs.lay(bare);
    let want = theirs.last();

    // Into a chain that has the same numbers for others.
    let mut set = Set::new(folder.shop());
    let ours = row(&[1, 2, 3]);
    set.lay(ours.clone());
    (1..=3).for_each(|key| tuned(&mut set, key));
    let before = set.last();
    let most = set.steepest(set.heard.len() - 4800);
    let from = set.heard.len();
    let coming = set.crew.take_in(&preset, states);
    let keys: Vec<u32> = coming.steps().map(|step| step.key).collect();
    assert_eq!((keys, coming.last, coming.solo), (vec![21, 22], 22, None));
    set.lay(coming);
    near(&set.last(), &want, 1e-4);
    let most = most.max(set.steepest(set.heard.len() - 4800));
    let steepest = set.steepest(from);
    assert!(steepest < most + 1.5 / 960.0, "{steepest} over {most}");

    // And what it took the place of is brought back as it was.
    set.lay(ours);
    assert_eq!(off(&set.last(), &before), 0.0);
}

#[test]
fn a_number_an_undo_went_back_past_is_not_given_to_another() {
    let folder = Folder::new("numbers");
    let mut set = Set::new(folder.shop());
    let one = row(&[1]);
    let mut two = row(&[1, 21]);
    two.last = 21;
    set.lay(two);
    set.lay(one);
    assert_eq!(set.crew.layout().last, 21);
}
