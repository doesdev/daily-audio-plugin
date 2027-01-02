//! A chain of plugins held from their own files: laid out, changed as
//! it plays, saved, and opened again, with and without all of them.

mod step;

use kit::look::{Look, Room};
use kit::{Event, Transport};
use kit_chain::crew::{Crew, Shop, Stands};
use kit_chain::layout::{Grip, Hears, Item, Layout, Parted, Split, Step, Which};
use kit_chain::outs::Out;
use kit_chain::parts::Kind;
use kit_chain::plan::{Gives, STEPS};
use kit_chain::stage::{Post, Song, Stage};
use kit_chain::tripwire::Tripwire;
use kit_chain::worn::Wear;
use kit_dsp::BandMix;
use kit_hold::{Format, What};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use step::{BAR, BARS, DRIVE, KEYED, LATE, LATER, LOOP_END, LOOP_START, LOOPING, SAYS, SLOW};

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;

// A folder of its own for each test, with the plugin in it as one that
// is installed.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, format: Format) -> Self {
        let folder = kit::built::scratch(&format!("kit-chain-{name}-{format:?}"));
        let this = Self(folder);
        this.has("Chain Step", "kit-chain-held-step", format);
        this
    }

    // Has `built`, one of the crate's examples, in it as `name`.
    fn has(&self, name: &str, built: &str, format: Format) {
        let examples = kit::built::folder().join("examples");
        let file = self.file(name, format);
        std::fs::copy(examples.join(kit_hold::file_of(built)), &file)
            .expect("`cargo test -p kit-chain` builds it, with no `--test`");
        let library = kit_hold::Library::open(&file).unwrap();
        assert!(library.alone());
    }

    fn file(&self, name: &str, format: Format) -> PathBuf {
        self.0.join(match format {
            Format::Clap => format!("{name}.clap"),
            Format::Vst3 => format!("{name}.vst3"),
        })
    }

    fn shop(&self) -> Shop {
        Shop {
            folders: vec![self.0.clone()],
            wire: None,
            songs: None,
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

// What a chain does is the same whichever it holds, so nearly all of it
// is seen with each.
const BOTH: [Format; 2] = [Format::Clap, Format::Vst3];

fn step(format: Format, key: u32) -> Step {
    let id = match format {
        Format::Clap => "dev.kit.chain-step",
        Format::Vst3 => step::VST3_ID,
    };
    Step {
        key,
        which: Which {
            file: "Chain Step".into(),
            format,
            id: id.into(),
            name: "Chain Step".into(),
            maker: "kit".into(),
            version: "0.1.0".into(),
        },
        wear: Wear {
            matched: false,
            ..Wear::default()
        },
        hears: Hears::Track,
        gives: None,
        outs: None,
        alone: false,
    }
}

fn row(format: Format, keys: &[u32]) -> Layout {
    let step = |key: &u32| Item::Step(step(format, *key));
    Layout {
        items: keys.iter().map(step).collect(),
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
    // What is played, by the sample it is played at.
    notes: Vec<(usize, [u8; 3])>,
    // How long it waits between one stretch of the song and the next.
    // Those who come have to hear it faster than it goes by.
    pace: Duration,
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
            notes: Vec::new(),
            pace: Duration::from_millis(1),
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
            let now = self
                .notes
                .iter()
                .filter(|(when, _)| (at..at + BLOCK).contains(when));
            let now = now.map(|(when, data)| Event {
                offset: (when - at) as u32,
                data: *data,
            });
            stage.hear(&now.collect::<Vec<_>>());
            stage.play(&self.post, [&mut l, &mut r], [&key, &key], &self.song);
            assert_eq!(l, r);
            self.heard.extend(l);
        }
    }

    // Plays on, as a host would, until the chain is what is wanted.
    fn settle(&mut self) {
        // It goes by the song, which goes by as fast as this machine can
        // play it: six seconds on two busy cores, and over twenty once on
        // a slow one. One that is stuck plays on for ever.
        let until = Instant::now() + Duration::from_secs(60);
        let from = self.heard.len();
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
                assert!(
                    Instant::now() < until,
                    "it never got there in {} s of the song, waiting to be started again: {}",
                    (self.heard.len() - from) as f32 / RATE,
                    self.crew.waits()
                );
                std::thread::sleep(self.pace);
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
    for format in BOTH {
        let folder = Folder::new("changed", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1, 2, 3]));
        assert_eq!(set.crew.stands(1), Some(Stands::Plays));
        assert_eq!(set.crew.stands(9), None);
        (1..=3).for_each(|key| tuned(&mut set, key));
        let before = set.last();

        // As one laid out so from the start, and set the same.
        let fresh = |keys: &[u32]| {
            let mut set = Set::new(folder.shop());
            set.lay(row(format, keys));
            keys.iter().for_each(|key| tuned(&mut set, *key));
            set.last()
        };
        for keys in [&[2, 1, 3][..], &[2, 3], &[3, 2], &[1, 3, 2], &[1, 2, 3]] {
            let from = set.heard.len();
            let most = set.steepest(from - 4800);
            set.lay(row(format, keys));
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
}

#[test]
fn a_chain_that_is_later_waits_for_the_host_and_says_how_late() {
    for format in BOTH {
        let folder = Folder::new("later", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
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
}

#[test]
fn a_mix_by_band_makes_its_step_wait_as_long_as_it_needs() {
    for format in BOTH {
        let folder = Folder::new("bands", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
        let mut layout = row(format, &[1]);
        let Item::Step(one) = &mut layout.items[0] else {
            panic!("a step");
        };
        one.wear.mix = BandMix {
            count: 2,
            borders: [4000.0; 5],
            mixes: [0.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            at_once: false,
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
}

#[test]
fn a_sidechain_hears_the_track_or_any_joint_before_it() {
    for format in BOTH {
        let folder = Folder::new("keyed", format);
        let mut set = Set::new(folder.shop());
        let mut layout = row(format, &[1, 2]);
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
}

#[test]
fn splits_solo_and_hands_reach_the_plugins_inside() {
    for format in BOTH {
        let folder = Folder::new("split", format);
        let mut set = Set::new(folder.shop());
        let split = |parted| {
            Item::Split(Split {
                key: 9,
                parted,
                lanes: vec![vec![step(format, 1)], vec![step(format, 2)]],
            })
        };
        let mut layout = row(format, &[]);
        layout.items = vec![
            split(Parted::By(Kind::MidSide)),
            Item::Step(step(format, 3)),
        ];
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
        set.crew.with(2, |held| {
            assert!((held.value(DRIVE).unwrap() - 3.0).abs() < 1e-9)
        });
    }
}

#[test]
fn what_is_turned_in_a_plugins_own_editor_is_told_in_its_own_units() {
    for format in BOTH {
        let folder = Folder::new("turned", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
        set.crew.moved();
        let library =
            unsafe { libloading::Library::new(folder.file("Chain Step", format)) }.unwrap();
        let nudged = unsafe { library.get::<extern "C" fn()>(b"step_nudged\0") };
        nudged.unwrap()();
        let until = Instant::now() + Duration::from_secs(10);
        let to = loop {
            assert!(Instant::now() < until, "{format:?}: nobody was told");
            set.play(BLOCK);
            let moved = set.crew.moved();
            let to = moved.iter().find_map(|(key, moved)| match moved.what {
                What::To(to) => Some((*key, moved.id, to)),
                _ => None,
            });
            match to {
                Some(to) => break to,
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        assert_eq!((to.0, to.1), (1, DRIVE));
        assert!((to.2 - 6.0).abs() < 1e-5, "{format:?}: {to:?}");
    }
}

#[test]
fn a_held_plugin_is_told_the_loop_and_which_bar_it_is() {
    for format in BOTH {
        let folder = Folder::new("song", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
        let song = Transport {
            playing: true,
            tempo: Some(120.0),
            beats: Some(50.0),
            signature: Some((4, 4)),
            looping: true,
            cycle: Some((32.0, 64.0)),
            ..Transport::default()
        };
        // A VST3 has no word for which bar it is.
        let counted = match format {
            Format::Clap => 20.0,
            Format::Vst3 => 12.0,
        };
        // As the host counts them, or by the signature where it does not.
        for (bar_number, bars) in [(Some(20), counted), (None, 12.0)] {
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
}

#[test]
fn a_project_opens_as_it_was_kept_even_where_a_plugin_is_missing() {
    for format in BOTH {
        let folder = Folder::new("kept", format);
        let mut set = Set::new(folder.shop());
        let mut layout = row(format, &[1, 2]);
        layout.items.push(Item::Split(Split {
            key: 5,
            parted: Parted::By(Kind::Pitch {
                bands: 2,
                ends: std::array::from_fn(|k| if k == 0 { 500.0 } else { 1000.0 }),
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
        other.lay(row(format, &[7]));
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
            songs: None,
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
}

#[test]
fn a_render_that_follows_a_project_being_opened_is_whole_from_its_first_sample() {
    for format in BOTH {
        let folder = Folder::new("render", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
        set.crew.set(1, DRIVE, 5.0);
        set.play(BLOCK);
        let kept = set.crew.save();

        let mut other = Set::new(folder.shop());
        assert_eq!(other.crew.open(row(format, &[1]), kept), None);
        other.play(4800);
        let want: Vec<f32> = (0..4800)
            .map(|i| (5.0 * tone(i)).tanh() / 5.0f32.tanh())
            .collect();
        near(&other.heard, &want, 1e-6);
    }
}

// A render goes by far faster than it would be heard, so anyone taken
// out to be started again would never catch up with it.
#[test]
fn a_render_never_waits_for_a_plugin_that_would_be_started_again() {
    for format in BOTH {
        let folder = Folder::new("rendered", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1, 2]));
        set.crew.set(1, LATE, 300.0);
        set.crew.set(1, LATER, 40.0);
        set.play(BLOCK * 4);
        set.settle();
        assert_eq!(set.late(), 300);

        let heard = |set: &mut Set, what: &str| {
            let (from, late) = (set.heard.len(), set.late());
            for _ in 0..200 {
                assert_eq!(set.crew.pump(), None, "{what}");
                set.play(BLOCK * 8);
            }
            let all = from + late..set.heard.len();
            let want: Vec<f32> = all.clone().map(|i| tone(i - late)).collect();
            near(&set.heard[all], &want, 1e-6);
        };
        for what in ["once", "and once more"] {
            set.crew.rendering(true);
            set.restart(300);
            assert_eq!(set.late(), 340, "{what}");
            heard(&mut set, what);

            // It would be later still: not until the render is over.
            set.crew.set(1, LATE, 500.0);
            set.play(BLOCK);
            heard(&mut set, what);
            set.crew.set(1, LATE, 300.0);
            set.play(BLOCK);
            heard(&mut set, what);

            set.crew.rendering(false);
            set.restart(300);
            assert_eq!(set.late(), 300, "{what}: played again");
            set.settle();
            heard(&mut set, what);
        }

        set.crew.rendering(true);
        set.restart(300);
        set.crew.set(1, LATE, 500.0);
        set.play(BLOCK * 4);
        heard(&mut set, "moved in a render");
        set.crew.rendering(false);
        set.restart(300);
        assert_eq!(set.late(), 500, "and is what was asked for after");
        set.settle();
        assert_eq!(set.crew.stands(1), Some(Stands::Plays));
        heard(&mut set, "played after");
    }
}

#[test]
fn a_render_begins_with_nothing_of_what_was_played_before_it() {
    for format in BOTH {
        let folder = Folder::new("clean", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
        set.crew.set(1, LATE, 300.0);
        set.play(BLOCK * 4);
        set.settle();
        set.crew.rendering(true);
        for what in ["after playing", "after another render"] {
            set.play(BLOCK * 20);
            let from = set.heard.len();
            set.restart(300);
            set.play(BLOCK * 20);
            let first = &set.heard[from..from + 300];
            assert!(first.iter().all(|x| *x == 0.0), "{what}, {format:?}");
        }
    }
}

#[test]
fn one_whose_name_the_tripwire_kept_opens_resting_until_tried_again() {
    for format in BOTH {
        let folder = Folder::new("wire", format);
        let wires = folder.0.join("wires");
        let shop = || Shop {
            folders: vec![folder.0.clone()],
            wire: Some(Arc::new(Tripwire::new(wires.clone()))),
            songs: None,
        };
        let mut set = Set::new(shop());
        set.lay(row(format, &[1]));
        assert_eq!(set.crew.stands(1), Some(Stands::Plays));
        drop(set);
        // As a host that never came back from it leaves it.
        let kept = match format {
            Format::Clap => "Chain Step",
            Format::Vst3 => "Chain Step.vst3",
        };
        std::fs::write(wires.join("1-1.wire"), kept).unwrap();

        let mut set = Set::new(shop());
        set.lay(row(format, &[1]));
        let stopped = "This stopped the program last time".to_string();
        assert_eq!(set.crew.stands(1), Some(Stands::Not(stopped)));
        set.crew.try_again(1);
        set.settle();
        assert_eq!(set.crew.stands(1), Some(Stands::Plays));
    }
}

#[test]
fn playing_a_chain_of_held_plugins_allocates_nothing() {
    for format in BOTH {
        let folder = Folder::new("allocates", format);
        let mut set = Set::new(folder.shop());
        let mut layout = row(format, &[1, 2]);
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
}

#[test]
fn a_chain_as_long_as_there_may_be_plays_every_plugin_in_it() {
    let format = Format::Clap;
    let folder = Folder::new("long", format);
    let ends = |keys: &[u32]| {
        let mut set = Set::new(folder.shop());
        // Those who come hear the song faster than it goes by. As many
        // as this, built as a test is, hardly do on a busy machine: some
        // never got there. So it goes by at a quarter of its speed.
        set.pace = 4 * Duration::from_secs_f32(1600.0 / RATE);
        let mut layout = row(format, keys);
        layout.last = 99;
        // As a project would have it, with more than there is room for.
        set.lay(Layout::read(&layout.write()));
        let at = |key: &u32| set.crew.stands(*key) == Some(Stands::Plays);
        let plays = keys.iter().filter(|key| at(key)).count();
        tuned(&mut set, 1);
        tuned(&mut set, STEPS as u32);
        (plays, set.last())
    };
    let (two, short) = ends(&[1, STEPS as u32]);
    let all: Vec<u32> = (1..=STEPS as u32 + 3).collect();
    let (full, long) = ends(&all);
    assert_eq!((two, full), (2, STEPS));
    // Those between do nothing, and nothing is what they do.
    assert_eq!(off(&short, &long), 0.0);
}

#[test]
fn a_step_that_is_not_ours_allocates_nothing_while_it_is_looked_at() {
    let folder = kit::built::scratch("kit-chain-stranger");
    let built = kit::built::folder()
        .join("examples")
        .join(kit_hold::file_of("kit-chain-held-stranger"));
    std::fs::copy(&built, folder.join("Old Faithful.clap"))
        .expect("`cargo test -p kit-chain` builds it, with no `--test`");
    let mut set = Set::new(Shop {
        folders: vec![folder],
        wire: None,
        songs: None,
    });
    set.crew.shows_guests(Box::new(|_| Arc::new(|_, _| None)));
    let which = Which {
        file: "Old Faithful".into(),
        format: Format::Clap,
        id: "com.somebody.faithful".into(),
        name: "Old Faithful".into(),
        ..Which::default()
    };
    set.lay(Layout {
        items: vec![Item::Step(Step {
            key: 1,
            which,
            ..Step::default()
        })],
        last: 1,
        ..Layout::default()
    });
    let guests = set.crew.guests();
    let [guest] = &guests[..] else {
        panic!("one is there: {:?}", set.crew.stands(1));
    };
    let room = Arc::new(Room::own());
    guest.open_in(room.clone());
    let look = Look::into(room);
    guest.wanted();
    set.crew.tend_guests();
    look.hear_change(Some(kit::Wants::AsLoud));
    let (mut l, mut r) = ([0.1; BLOCK], [0.1; BLOCK]);
    let (key, song) = ([0.0; BLOCK], Song::default());
    let (stage, post) = (set.stage.as_mut().unwrap(), &set.post);
    let made = kit_test::allocations(|| {
        for _ in 0..200 {
            stage.play(post, [&mut l, &mut r], [&key, &key], &song);
        }
    });
    assert_eq!(made, 0);
    assert!(look.written() > 100 * BLOCK as u64, "it was looked at");
}

#[test]
fn a_presets_chain_comes_in_as_it_was_saved_with_no_jump_and_goes_out_again() {
    for format in BOTH {
        let folder = Folder::new("preset", format);
        let mut theirs = Set::new(folder.shop());
        let mut preset = row(format, &[1, 2]);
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
        let ours = row(format, &[1, 2, 3]);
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
}

#[test]
fn a_number_an_undo_went_back_past_is_not_given_to_another() {
    for format in BOTH {
        let folder = Folder::new("numbers", format);
        let mut set = Set::new(folder.shop());
        let one = row(format, &[1]);
        let mut two = row(format, &[1, 21]);
        two.last = 21;
        set.lay(two);
        set.lay(one);
        assert_eq!(set.crew.layout().last, 21);
    }
}

#[test]
fn one_that_is_here_only_in_the_other_format_says_so_and_keeps_what_it_saved() {
    for (here, asked, why) in [
        (
            Format::Vst3,
            Format::Clap,
            "Only its VST3 is on this computer, and this is its CLAP",
        ),
        (
            Format::Clap,
            Format::Vst3,
            "Only its CLAP is on this computer, and this is its VST3",
        ),
    ] {
        let folder = Folder::new("other", here);
        let mut set = Set::new(folder.shop());
        let states = [(1, b"what it saved".to_vec())].into();
        set.crew.open(row(asked, &[1]), states);
        set.restart(0);
        set.settle();
        assert_eq!(set.crew.stands(1), Some(Stands::Not(why.into())));
        assert_eq!(set.crew.save(), [(1, b"what it saved".to_vec())]);
    }
}

#[test]
fn a_file_the_tripwire_kept_in_one_format_is_not_kept_in_the_other() {
    let folder = Folder::new("wires", Format::Vst3);
    let wires = folder.0.join("wires");
    std::fs::create_dir_all(&wires).unwrap();
    std::fs::write(wires.join("1-1.wire"), "Chain Step").unwrap();
    let mut set = Set::new(Shop {
        folders: vec![folder.0.clone()],
        wire: Some(Arc::new(Tripwire::new(wires))),
        songs: None,
    });
    set.lay(row(Format::Vst3, &[1]));
    assert_eq!(set.crew.stands(1), Some(Stands::Plays));
}

#[test]
fn a_chain_has_both_formats_in_it_at_once() {
    let folder = Folder::new("mixed", Format::Clap);
    let other = Folder::new("mixed", Format::Vst3);
    let mut set = Set::new(Shop {
        folders: vec![folder.0.clone(), other.0.clone()],
        wire: None,
        songs: None,
    });
    let mut layout = row(Format::Clap, &[1]);
    layout.items.extend(row(Format::Vst3, &[2]).items);
    set.lay(layout);
    set.crew.set(1, DRIVE, 3.0);
    set.crew.set(2, DRIVE, 1.5);
    let driven = |x: f32, by: f32| (x * by).tanh() / by.tanh();
    let want: Vec<f32> = (0..4800)
        .map(|i| driven(driven(tone(i), 3.0), 1.5))
        .collect();
    near(&set.last(), &want, 1e-5);
}

// ---- Instruments, and what is played to them

const ON: [u8; 3] = [0x90, 60, 127];
const OFF: [u8; 3] = [0x80, 60, 0];

// One that gives a level for as long as a key is down.
fn voice(format: Format, key: u32) -> Step {
    let id = match format {
        Format::Clap => "dev.kit.held-voice",
        Format::Vst3 => "11110901222209023333090344440904",
    };
    let mut step = step(format, key);
    step.which.file = "Held Voice".into();
    step.which.name = "Held Voice".into();
    step.which.id = id.into();
    step
}

fn with_a_voice(name: &str, format: Format) -> Folder {
    let folder = Folder::new(name, format);
    folder.has("Held Voice", "kit-chain-held-voice", format);
    folder
}

fn chain_of(steps: Vec<Step>) -> Layout {
    Layout {
        items: steps.into_iter().map(Item::Step).collect(),
        last: 20,
        ..Layout::default()
    }
}

impl Set {
    // Plays `data` as the next stretch begins, and gives when that is.
    fn strike(&mut self, data: [u8; 3]) -> usize {
        let at = self.heard.len();
        self.notes.push((at, data));
        at
    }

    // How far over the tone the last of what was heard is, which is
    // that much throughout.
    #[track_caller]
    fn over(&mut self) -> f32 {
        let late = self.late();
        self.play(14_400);
        let from = self.heard.len() - 1024;
        let over = |i: usize| self.heard[i] - tone(i + 48_000 - late);
        let all: Vec<f32> = (from..self.heard.len()).map(over).collect();
        near(&all, &vec![all[0]; 1024], 1e-5);
        (all[0] * 1e4).round() / 1e4
    }
}

#[test]
fn an_instrument_adds_what_is_played_to_the_sound_that_reaches_it() {
    for format in BOTH {
        let folder = with_a_voice("voice", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[1]));
        set.crew.set(1, LATE, 300.0);
        set.play(BLOCK * 4);
        set.settle();
        // After one that is late, it is played as late as the sound is.
        set.lay(chain_of(vec![
            step(format, 1),
            voice(format, 2),
            step(format, 3),
        ]));
        assert_eq!(set.crew.stands(2), Some(Stands::Plays));
        let at = set.heard.len();
        set.notes = vec![(at + 1005, ON), (at + 3010, OFF)];
        set.play(9600);
        for (i, heard) in set.heard.iter().enumerate().skip(at + 300) {
            let down = (at + 1305..at + 3310).contains(&i);
            let want = tone(i - 300) + if down { 1.0 } else { 0.0 };
            let off = (heard - want).abs();
            assert!(off < 1e-5, "{format:?} {}: {off}", i - at);
        }
    }
}

#[test]
fn no_note_is_left_hanging_whatever_is_done_to_the_chain_it_plays_in() {
    for format in BOTH {
        let folder = with_a_voice("hangs", format);
        let mut set = Set::new(folder.shop());
        let (a, b, v) = (step(format, 1), step(format, 2), voice(format, 3));
        let off = |mut one: Step| {
            one.wear.on = false;
            one
        };
        let deaf = |mut one: Step| {
            one.wear.notes = false;
            one
        };
        let rows = [
            // What it is changed to with the key down, and whether that
            // is heard then.
            (vec![v.clone(), a.clone()], 1.0),
            (vec![b.clone(), v.clone(), a.clone()], 1.0),
            (vec![b.clone(), off(v.clone())], 0.0),
            (vec![b.clone()], 0.0),
            (vec![deaf(v.clone())], 0.0),
        ];
        for (k, (after, heard)) in rows.into_iter().enumerate() {
            set.lay(chain_of(vec![a.clone(), v.clone()]));
            assert_eq!(set.over(), 0.0, "{format:?} {k}, before");
            set.strike(ON);
            assert_eq!(set.over(), 1.0, "{format:?} {k}, struck");
            set.lay(chain_of(after.clone()));
            assert_eq!(set.over(), heard, "{format:?} {k}, changed");
            set.strike(OFF);
            assert_eq!(set.over(), 0.0, "{format:?} {k}, let go");
            // Nor does it come back with the plugin.
            set.lay(chain_of(vec![a.clone(), v.clone()]));
            assert_eq!(set.over(), 0.0, "{format:?} {k}, brought back");
        }

        // One put in under a key that is down plays it.
        set.lay(chain_of(vec![a.clone()]));
        set.strike(ON);
        assert_eq!(set.over(), 0.0);
        set.lay(chain_of(vec![a.clone(), v.clone()]));
        assert_eq!(set.over(), 1.0, "{format:?}");
        // The host goes elsewhere in the song, and never says that it was
        // let go of.
        set.stage.as_mut().unwrap().reset();
        set.play(BLOCK);
        assert_eq!(set.over(), 0.0, "{format:?}");
    }
}

// One that plays what is played to it an octave up, and nothing else.
fn octave(format: Format, key: u32, gives: Option<Gives>) -> Step {
    let id = match format {
        Format::Clap => "dev.kit.held-octave",
        Format::Vst3 => "11110911222209123333091344440914",
    };
    let mut step = step(format, key);
    step.which.file = "Held Octave".into();
    step.which.name = "Held Octave".into();
    step.which.id = id.into();
    Step { gives, ..step }
}

#[test]
fn notes_a_held_plugin_plays_are_heard_after_it_as_a_person_has_it() {
    for format in BOTH {
        let folder = with_a_voice("pipes", format);
        folder.has("Held Octave", "kit-chain-held-octave", format);
        let mut set = Set::new(folder.shop());
        let v = voice(format, 3);
        let off = |mut one: Step| {
            one.wear.on = false;
            one
        };
        let deaf = |mut one: Step| {
            one.wear.notes = false;
            one
        };
        let maker = |gives| octave(format, 1, gives);
        use Gives::*;
        // How many keys the voice after it then has down for one struck.
        let rows = [
            (vec![maker(None), v.clone()], 1.0),
            (vec![maker(Some(Too)), v.clone()], 2.0),
            (vec![maker(Some(Instead)), v.clone()], 1.0),
            (vec![deaf(maker(Some(Instead))), v.clone()], 0.0),
            // One that is off is gone by.
            (vec![off(deaf(maker(Some(Instead)))), v.clone()], 1.0),
            (vec![maker(Some(Nothing)), v.clone()], 1.0),
            // Only those after it hear it.
            (vec![v.clone(), maker(Some(Too))], 1.0),
            (vec![v.clone()], 1.0),
        ];
        for (k, (chain, keys)) in rows.iter().enumerate() {
            set.lay(chain_of(chain.clone()));
            set.strike(ON);
            assert_eq!(set.over(), *keys, "{format:?} {k}, struck");
            set.strike(OFF);
            assert_eq!(set.over(), 0.0, "{format:?} {k}, let go");
        }
        assert_eq!(set.crew.gives(3), None, "{format:?}: it plays none");
        // And from each to the next with the key down all along.
        set.strike(ON);
        for (k, (chain, keys)) in rows.iter().chain(&rows).enumerate() {
            set.lay(chain_of(chain.clone()));
            assert_eq!(set.over(), *keys, "{format:?} {k}, changed");
        }
        set.strike(OFF);
        assert_eq!(set.over(), 0.0, "{format:?}, at last");
    }
}

#[test]
fn how_an_instrument_is_set_is_for_what_it_adds_and_never_for_what_reaches_it() {
    for format in BOTH {
        let folder = with_a_voice("adds", format);
        let mut set = Set::new(folder.shop());
        let mut one = voice(format, 1);
        set.lay(chain_of(vec![one.clone()]));
        set.strike(ON);
        let mut wears = |wear: Wear| {
            one.wear = wear;
            set.lay(chain_of(vec![one.clone()]));
            set.over()
        };
        let plain = Wear::default();
        assert_eq!(wears(plain), 1.0, "there is nothing to be matched to");
        let half = BandMix::plain(0.5);
        assert_eq!(wears(Wear { mix: half, ..plain }), 0.5);
        let none = BandMix::plain(0.0);
        assert_eq!(wears(Wear { mix: none, ..plain }), 0.0);
        let trim = 20.0 * 0.25f32.log10();
        assert_eq!(wears(Wear { trim, ..plain }), 0.25);
        assert_eq!(
            wears(Wear {
                on: false,
                trim,
                ..plain
            }),
            0.0
        );
        assert_eq!(
            wears(Wear {
                on: true,
                trim,
                ..plain
            }),
            0.25
        );
    }
}

// One with three outputs: nothing on the first, one on the second and
// two on the third, which is one channel.
fn drums(format: Format, key: u32, outs: Option<Vec<Out>>) -> Step {
    let id = match format {
        Format::Clap => "test.strict",
        Format::Vst3 => "AAAA0001000000020000000300000004",
    };
    let mut step = step(format, key);
    step.which.file = "Held Drums".into();
    step.which.name = "Held Drums".into();
    step.which.id = id.into();
    Step { outs, ..step }
}

#[test]
fn every_output_of_an_instrument_is_heard_once_it_is_asked_for_each_at_its_level() {
    for format in BOTH {
        let folder = Folder::new("outs", format);
        folder.has("Held Drums", "kit-chain-held-drums", format);
        let mut set = Set::new(folder.shop());
        set.lay(row(format, &[2]));
        let mut heard = |outs: Option<Vec<Out>>| {
            let from = set.heard.len();
            set.lay(chain_of(vec![step(format, 2), drums(format, 1, outs)]));
            assert_eq!(set.crew.stands(1), Some(Stands::Plays), "{format:?}");
            let over = set.over();
            // There is no step in what is heard as it is changed.
            let steep = set.steepest(from.max(1));
            assert!(steep < 0.05, "{format:?}: {steep}");
            over
        };
        let at = |level: f32| Out {
            level,
            ..Out::default()
        };
        let off = Out {
            on: false,
            ..Out::default()
        };
        let half = at(20.0 * 0.5f32.log10());
        // As every chain from before there was more than its first.
        assert_eq!(heard(None), 0.0, "{format:?}");
        for (outs, wanted) in [
            (vec![], 3.0),
            (vec![at(0.0), half], 2.5),
            (vec![at(0.0), off, half], 1.0),
            (vec![off, at(0.0), off], 1.0),
            (vec![off, off, off], 0.0),
        ] {
            assert_eq!(heard(Some(outs.clone())), wanted, "{format:?} {outs:?}");
        }
        assert_eq!(heard(None), 0.0, "{format:?}: its first alone again");
        assert_eq!(set.restarts, 1, "the host is not troubled with it");
        let names = set.crew.outputs(1).expect("it has several");
        assert_eq!(names.len(), 3, "{names:?}");
        assert_eq!(set.crew.outputs(2), None, "one is nothing to choose of");
    }
}

// A split by output with `lanes`, the drums before it.
fn drums_down(format: Format, outs: &[Out], lanes: Vec<Vec<Step>>) -> Layout {
    let mut layout = chain_of(vec![drums(format, 1, Some(outs.to_vec()))]);
    layout.items.push(Item::Split(Split {
        key: 9,
        parted: Parted::Outs,
        lanes,
    }));
    layout
}

#[test]
fn an_output_goes_down_a_lane_of_its_own_and_only_what_is_there_is_done_to_it() {
    for format in BOTH {
        let folder = Folder::new("down", format);
        folder.has("Held Drums", "kit-chain-held-drums", format);
        let mut set = Set::new(folder.shop());
        set.lay(chain_of(vec![drums(format, 1, Some(vec![]))]));
        assert_eq!(set.over(), 3.0, "{format:?}");
        let mut heard = |layout: Layout| {
            let from = set.heard.len();
            set.lay(layout);
            let over = set.over();
            let steep = set.steepest(from.max(1));
            assert!(steep < 0.05, "{format:?}: a step of {steep}");
            over
        };
        let to = |lane: usize| Out {
            lane,
            ..Out::default()
        };
        // One is on the second of its outputs and two on the third. A
        // split with nothing in it changes nothing, wherever each goes.
        let nothing = || vec![vec![]; 3];
        for lanes in [[0, 0, 0], [0, 1, 2], [0, 2, 1], [2, 1, 1], [0, 7, 7]] {
            let layout = drums_down(format, &lanes.map(to), nothing());
            assert_eq!(heard(layout), 3.0, "{format:?} {lanes:?}");
        }
        // With no sound let through a lane, what is sent there is gone.
        let shut = |key: u32| {
            let mut shut = step(format, key);
            shut.wear.matched = false;
            shut.wear.trim = -24.0;
            shut
        };
        let less = kit::level::db_to_gain(-24.0);
        for (lanes, wanted) in [
            ([0, 0, 0], 3.0),
            ([0, 1, 0], 2.0 + less),
            ([0, 2, 1], 1.0 + 2.0 * less),
            ([0, 1, 1], 3.0 * less),
        ] {
            let layout = drums_down(format, &lanes.map(to), vec![vec![], vec![shut(3)], vec![]]);
            let over = heard(layout);
            assert!((over - wanted).abs() < 2e-3, "{format:?} {lanes:?}: {over}");
        }
        // It is heard whole again with the split gone.
        let gone = chain_of(vec![drums(format, 1, Some([0, 1, 2].map(to).to_vec()))]);
        assert_eq!(heard(gone), 3.0, "{format:?}");
        assert_eq!(set.restarts, 1, "the host is not troubled with it");
    }
}

#[test]
fn an_instrument_with_one_output_is_the_same_whether_all_are_asked_for_or_not() {
    for format in BOTH {
        let folder = with_a_voice("one-out", format);
        let mut set = Set::new(folder.shop());
        set.lay(chain_of(vec![voice(format, 1)]));
        set.strike(ON);
        assert_eq!(set.over(), 1.0);
        for (level, wanted) in [(0.0, 1.0), (20.0 * 0.25f32.log10(), 0.25)] {
            let outs = Some(vec![Out {
                level,
                ..Out::default()
            }]);
            let one = voice(format, 1);
            set.lay(chain_of(vec![Step { outs, ..one }]));
            set.strike(ON);
            assert_eq!(set.over(), wanted, "{format:?}");
        }
    }
}

#[test]
fn notes_played_to_a_chain_of_held_plugins_allocate_nothing() {
    for format in BOTH {
        let folder = with_a_voice("quietly", format);
        let mut set = Set::new(folder.shop());
        folder.has("Held Octave", "kit-chain-held-octave", format);
        let pipes = octave(format, 3, Some(Gives::Too));
        folder.has("Held Drums", "kit-chain-held-drums", format);
        let apart = [0, 1, 2].map(|lane| Out {
            lane,
            ..Out::default()
        });
        let kit = drums(format, 4, Some(apart.to_vec()));
        set.lay(chain_of(vec![
            pipes,
            voice(format, 1),
            kit,
            step(format, 2),
        ]));
        let mut layout = set.crew.layout().clone();
        let own = step(format, 5);
        layout.items.push(Item::Split(Split {
            key: 9,
            parted: Parted::Outs,
            lanes: vec![vec![], vec![own], vec![]],
        }));
        set.lay(layout);
        assert_eq!(set.crew.stands(1), Some(Stands::Plays));
        assert_eq!(set.crew.stands(4), Some(Stands::Plays));
        assert_eq!(set.crew.stands(3), Some(Stands::Plays));
        let stage = set.stage.as_mut().unwrap();
        let events: Vec<Event> = (0..64)
            .map(|k| Event {
                offset: k,
                data: if k % 2 == 0 { ON } else { OFF },
            })
            .collect();
        let (mut l, mut r, key) = ([0.1; BLOCK], [0.1; BLOCK], [0.0; BLOCK]);
        let song = Song::default();
        let count = kit_test::allocations(|| {
            for _ in 0..100 {
                stage.hear(&events);
                stage.play(&set.post, [&mut l, &mut r], [&key, &key], &song);
            }
            stage.reset();
            stage.play(&set.post, [&mut l, &mut r], [&key, &key], &song);
        });
        assert_eq!(count, 0, "{format:?}");
    }
}
