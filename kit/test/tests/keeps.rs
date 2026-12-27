//! A plugin that keeps more with a project than its settings, loaded
//! through each format the way a host loads it. One set of cases for
//! both: a project must not open differently by the format it was
//! saved from.

use kit::state::{self, Adopt};
use kit::{Adopted, Block, Built, Info, Keep, Param, Parts, Plugin, Role, Runner, Spec, range};
use kit::{Desk, Hand, Shared, Side, Transport, meter};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const LEVEL: u32 = 10;

// What `Keeps` makes of its parts: how loud, as its one part says.
struct Loud(f32);

// Plays what comes in at its Level setting times the gain it keeps,
// and counts on a meter how many times it was handed a new one.
struct Keeps(f64);

impl Plugin for Keeps {
    const INFO: &'static Info = &Info {
        name: "Keeps",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Keeps a gain with the project",
        version: "0.1.0",
        clap_id: "dev.kit.keeps",
        vst3_processor: [0x1212_0001, 0x2323_0002, 0x3434_0003, 0x4545_0004],
        vst3_controller: [0x5656_0005, 0x6767_0006, 0x7878_0007, 0x8989_0008],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(LEVEL, "level", "Level", "", (0.0, 2.0, 1.0), "")];
    const METERS: &'static [Param] = &[meter(12, "news", "News")];

    fn new() -> Self {
        Self(0.0)
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    // Off the audio thread, so it may do what `process` may not.
    fn build(parts: &Parts) -> Option<Built> {
        let said = parts.get("gain").and_then(|b| std::str::from_utf8(b).ok());
        let gain = said.and_then(|text| text.parse().ok()).unwrap_or(1.0);
        Some(Box::new(Loud(gain)))
    }

    // What this plugin saved before it was built on the kit:
    // `OLD1:gain:level`, the level as a person reads it.
    fn adopt(bytes: &[u8]) -> Option<Adopted> {
        let text = std::str::from_utf8(bytes).ok()?.strip_prefix("OLD1:")?;
        let (gain, level) = text.split_once(':')?;
        let mut parts = Parts::new();
        parts.put("gain", gain.as_bytes());
        Some(Adopted {
            settings: vec![(LEVEL, level.parse::<f64>().ok()? / 2.0)],
            learnt: vec![(LEVEL, 74)],
            parts,
        })
    }

    fn process(&mut self, block: &mut Block) {
        if block.kept_is_new() {
            self.0 += 1.0;
        }
        let gain = block.kept::<Loud>().map_or(1.0, |loud| loud.0);
        let level = block.value(0) * gain;
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * level);
        }
        block.meter(0, self.0 / 1000.0);
    }
}

fn spec() -> Spec {
    Spec::of::<Keeps>()
}

fn parts_of(gain: &str) -> Parts {
    let mut parts = Parts::new();
    parts.put("gain", gain.as_bytes());
    // Something the plugin does not read, a few rows long, that must
    // come through whole all the same.
    parts.put("notes", &[0x4c; 300]);
    parts
}

// A project saved at Level 0.5 (a quarter of its travel) with `parts`.
fn saved(parts: &Parts) -> Vec<u8> {
    state::encode_whole(&spec(), &all(&spec(), 0.25), &[Some(21)], &[], parts)
}

// The plugin's one setting at `first` and the kit's own where they
// start.
fn all(spec: &Spec, first: f64) -> Vec<f64> {
    let mut values = spec.defaults();
    values[0] = first;
    values
}

// Either format's host, as far as these cases need one.
trait Stand {
    fn restore(&mut self, bytes: &[u8], at_a_time: usize, fails: bool) -> bool;
    fn save(&mut self, at_a_time: usize) -> Vec<u8>;
    /// What comes out for a steady 1.0 in.
    fn out(&mut self) -> f32;
    fn set_up_again(&mut self);
}

macro_rules! stand {
    ($host:ty, $manner:ty) => {
        impl Stand for $host {
            fn restore(&mut self, bytes: &[u8], at_a_time: usize, fails: bool) -> bool {
                let manner = <$manner>::of(at_a_time, fails);
                self.restore_through(bytes, manner)
            }

            fn save(&mut self, at_a_time: usize) -> Vec<u8> {
                self.save_through(<$manner>::of(at_a_time, false))
            }

            fn out(&mut self) -> f32 {
                for ch in 0..2 {
                    self.input(ch).fill(1.0);
                }
                self.block(64);
                self.output(0)[63]
            }

            fn set_up_again(&mut self) {
                self.offline(true);
                self.offline(false);
            }
        }
    };
}

trait Of {
    fn of(at_a_time: usize, fails_at_the_end: bool) -> Self;
}

impl Of for kit_vst3::testing::Manner {
    fn of(at_a_time: usize, fails_at_the_end: bool) -> Self {
        Self {
            at_a_time,
            fails_at_the_end,
        }
    }
}

impl Of for kit_clap::testing::Manner {
    fn of(at_a_time: usize, fails_at_the_end: bool) -> Self {
        Self {
            at_a_time,
            fails_at_the_end,
        }
    }
}

stand!(kit_vst3::testing::Host, kit_vst3::testing::Manner);
stand!(kit_clap::testing::Host, kit_clap::testing::Manner);

// A fresh instance in each format, by the format's name.
fn stands() -> Vec<(&'static str, Box<dyn Stand>)> {
    vec![
        (
            "VST3",
            Box::new(kit_vst3::testing::Host::load::<Keeps>(48_000.0, 64)),
        ),
        (
            "CLAP",
            Box::new(kit_clap::testing::Host::load::<Keeps>(48_000.0, 64)),
        ),
    ]
}

const WHOLE: usize = usize::MAX;

#[test]
fn what_a_plugin_keeps_opens_with_the_project_plays_and_is_saved_again() {
    for (format, mut host) in stands() {
        assert_eq!(host.out(), 1.0, "{format}: a new instance");
        let project = saved(&parts_of("3"));
        assert!(host.restore(&project, WHOLE, false), "{format}");
        // Level 0.5 of the settings, times the 3 it keeps.
        assert_eq!(host.out(), 1.5, "{format}");
        // Saved again it is the same project, to the byte: the part
        // the plugin never reads included.
        assert_eq!(host.save(WHOLE), project, "{format}");
        // And it is still there when the host sets the plugin up
        // again, which makes its audio side anew.
        host.set_up_again();
        assert_eq!(host.out(), 1.5, "{format}: set up again");
        // A project with nothing kept puts back what a new one has.
        assert!(host.restore(&saved(&Parts::new()), WHOLE, false));
        assert_eq!(host.out(), 0.5, "{format}: nothing kept");
    }
}

#[test]
fn a_project_loads_and_saves_whole_however_the_host_s_stream_behaves() {
    let project = saved(&parts_of("3"));
    for at_a_time in [1, 3, 7, 11, 12, 13, 255, 256, 4096, WHOLE] {
        for fails in [false, true] {
            for (format, mut host) in stands() {
                let how = format!("{format}, {at_a_time} at a time, fails at the end: {fails}");
                assert!(host.restore(&project, at_a_time, fails), "{how}");
                assert_eq!(host.out(), 1.5, "{how}");
                assert_eq!(host.save(at_a_time), project, "saving, {how}");
            }
        }
    }
}

#[test]
fn a_project_cut_short_opens_with_what_reads_of_it() {
    let project = saved(&parts_of("3"));
    let settings = state::encode(&spec(), &all(&spec(), 0.25)).len();
    for (format, mut host) in stands() {
        // The settings whole and the parts cut into: the settings are
        // taken, the part cut is not, and nothing is refused.
        for cut in [settings, settings + 5, settings + 30, project.len() - 1] {
            assert!(
                host.restore(&project[..cut], WHOLE, true),
                "{format} at {cut}"
            );
            let want = match cut == project.len() - 1 {
                // Only the last part was cut: the gain came through.
                true => 1.5,
                false => 0.5,
            };
            assert_eq!(host.out(), want, "{format} at {cut}");
        }
        // Not a state at all is still refused, and changes nothing.
        assert!(host.restore(&project, WHOLE, false));
        for junk in [&b""[..], b"KIT", b"junk and more junk"] {
            assert!(!host.restore(junk, WHOLE, false), "{format}: {junk:?}");
        }
        assert_eq!(host.out(), 1.5, "{format}: after junk");
    }
}

#[test]
fn a_project_an_older_build_saved_opens_and_is_saved_as_the_kit_s_from_then_on() {
    for (format, mut host) in stands() {
        // Through a stream that sips and fails, as a real one may.
        assert!(host.restore(b"OLD1:4:0.5", 3, true), "{format}");
        assert_eq!(host.out(), 2.0, "{format}");
        let now = host.save(WHOLE);
        let loaded = state::load(&spec(), |_| None, &now).expect("the kit's own state");
        assert_eq!(loaded.values, all(&spec(), 0.25), "{format}");
        assert_eq!(loaded.learnt[0], Some(74), "{format}");
        assert!(loaded.learnt[1..].iter().all(Option::is_none), "{format}");
        assert_eq!(loaded.parts.get("gain"), Some(&b"4"[..]), "{format}");
        // What is neither the kit's nor the older build's is refused.
        assert!(!host.restore(b"OLD2:4:0.5", WHOLE, false), "{format}");
        assert!(!host.restore(b"OLD1:4", WHOLE, false), "{format}");
        assert_eq!(host.out(), 2.0, "{format}: after a refusal");
    }
}

#[test]
fn every_format_reads_a_project_by_the_same_code() {
    // The one reader, given the same bytes, cannot answer two ways;
    // this holds that each format gives it the plugin's own `adopt`.
    let adopt: Adopt = Keeps::adopt;
    let read = state::load(&spec(), adopt, b"OLD1:4:0.5").expect("the older build's");
    for (format, mut host) in stands() {
        assert!(host.restore(b"OLD1:4:0.5", WHOLE, false));
        let again = state::load(&spec(), adopt, &host.save(WHOLE)).unwrap();
        assert_eq!(again, read, "{format}");
    }
}

// The audio side alone, with the host's side putting parts from
// another thread as an editor or a worker will.
#[test]
fn a_new_part_reaches_a_running_plugin_with_nothing_allocated_or_freed_there() {
    let keep = Arc::new(Keep::of::<Keeps>());
    let mut runner = Runner::<Keeps>::new(48_000.0, 64);
    runner.keep(keep.clone());
    let mut out = [0.0f32; 64];
    let mut block = |runner: &mut Runner<Keeps>| {
        runner.run(
            64,
            Transport::default(),
            |_, _, into| into.fill(1.0),
            |_, _, from| out[..from.len()].copy_from_slice(from),
            |_| {},
        );
        out[63]
    };
    assert_eq!(block(&mut runner), 1.0);

    let putting = {
        let keep = keep.clone();
        std::thread::spawn(move || {
            for n in 2..=400 {
                keep.put("gain", n.to_string().as_bytes());
                std::thread::yield_now();
            }
        })
    };
    let mut last = 1.0;
    let counted = kit_test::budget::allocations(|| {
        while last < 400.0 {
            let now = block(&mut runner);
            // Only ever newer: none arrives late, after a later one.
            assert!(now >= last, "{now} after {last}");
            last = now;
        }
    });
    putting.join().unwrap();
    assert_eq!(counted, 0, "the audio thread allocated or freed");
    // Each one taken was news once: as many as were taken, no more
    // than were put, the one at the start among them.
    let news = (runner.meters()[0] * 1000.0).round() as usize;
    assert!((2..=400).contains(&news), "{news}");
}

#[test]
fn saving_asks_nothing_of_the_audio_thread() {
    // Nothing a save reads is the runner's: it can be made and
    // dropped while the save goes on, and the bytes are the same.
    let keep = Arc::new(Keep::of::<Keeps>());
    keep.load(parts_of("3"));
    let shared = kit::Shared::new(&spec());
    let before = state::save(&spec(), &shared, &keep);
    let mut runner = Runner::<Keeps>::new(48_000.0, 64);
    runner.keep(keep.clone());
    runner.run(64, Transport::default(), |_, _, _| {}, |_, _, _| {}, |_| {});
    assert_eq!(state::save(&spec(), &shared, &keep), before);
    drop(runner);
    assert_eq!(state::save(&spec(), &shared, &keep), before);
    assert_eq!(state::parts(&before), parts_of("3"));
}

// ---- A plugin with a side of its own off the audio thread

// The page tells its side a gain, which the side keeps as a part, so
// it plays and is saved. `process` sends back the loudest sample of
// each block that had any sound, which the side keeps too: something
// only the audio thread knew, saved with the project.
struct Sided {
    common: Option<Arc<Common>>,
}

// What the two halves of a Sided hold in common: how many blocks have
// played, counted on the audio thread and read by the side with
// nothing sent between them.
#[derive(Default)]
struct Common {
    blocks: AtomicU32,
    // Added to every sample: what a project kept as its lift, put
    // here by the side for `process` to play. As the bits of an f32.
    lift: AtomicU32,
}

struct Desked {
    loudest: f32,
    dropped: u64,
    common: Arc<Common>,
    counted: u32,
    // How many peaks it has heard, which it puts nowhere until a save
    // asks for it.
    heard: u32,
}

impl Side for Desked {
    fn opened(&mut self, hand: &Hand) {
        let part = |name| {
            let bytes = hand.keep().get(name)?;
            String::from_utf8(bytes).ok()?.parse::<f32>().ok()
        };
        let lift = part("lift").unwrap_or(0.0);
        self.common.lift.store(lift.to_bits(), Ordering::Relaxed);
        self.loudest = part("loudest").unwrap_or(0.0);
        self.heard = part("heard").unwrap_or(0.0) as u32;
    }

    fn saving(&mut self, hand: &Hand) {
        hand.keep().put("heard", self.heard.to_string().as_bytes());
    }

    fn hear(&mut self, message: &str, hand: &Hand) {
        // The page's own JSON: here just a number.
        if message.parse::<f32>().is_ok() {
            hand.keep().put("gain", message.as_bytes());
            hand.say(&format!("{{\"gain\":{message}}}"));
        }
    }

    fn heard(&mut self, bytes: &[u8], hand: &Hand) {
        let Ok(peak) = <[u8; 4]>::try_from(bytes) else {
            return;
        };
        let peak = f32::from_le_bytes(peak);
        self.heard += 1;
        // The loudest it can be told of: it turns its own Level down,
        // as a person would, for the host to hear of.
        if peak == 2.0 {
            hand.set(0, 0.25);
        }
        self.loudest = self.loudest.max(peak);
        hand.keep()
            .put("loudest", self.loudest.to_string().as_bytes());
    }

    fn tick(&mut self, hand: &Hand) {
        if hand.dropped() != self.dropped {
            self.dropped = hand.dropped();
            hand.keep()
                .put("dropped", self.dropped.to_string().as_bytes());
        }
        let blocks = self.common.blocks.load(Ordering::Relaxed);
        if blocks != self.counted {
            self.counted = blocks;
            hand.keep().put("blocks", blocks.to_string().as_bytes());
        }
    }

    fn common(&self) -> Option<kit::Common> {
        Some(self.common.clone())
    }
}

impl Plugin for Sided {
    const INFO: &'static Info = &Info {
        name: "Sided",
        clap_id: "dev.kit.sided",
        vst3_processor: [0x1313_0001, 0x2424_0002, 0x3535_0003, 0x4646_0004],
        vst3_controller: [0x5757_0005, 0x6868_0006, 0x7979_0007, 0x8a8a_0008],
        ..*Keeps::INFO
    };
    const PARAMS: &'static [Param] = Keeps::PARAMS;
    // Room for three of its messages and no more.
    const BACK: usize = 24;

    fn new() -> Self {
        Self { common: None }
    }

    fn join(&mut self, common: &kit::Common) {
        self.common = common.clone().downcast::<Common>().ok();
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn build(parts: &Parts) -> Option<Built> {
        Keeps::build(parts)
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Desked {
            loudest: 0.0,
            dropped: 0,
            common: Arc::default(),
            counted: 0,
            heard: 0,
        }))
    }

    fn process(&mut self, block: &mut Block) {
        if let Some(common) = &self.common {
            common.blocks.fetch_add(1, Ordering::Relaxed);
        }
        let lift = self.common.as_ref().map_or(0.0, |common| {
            f32::from_bits(common.lift.load(Ordering::Relaxed))
        });
        let gain = block.kept::<Loud>().map_or(1.0, |loud| loud.0);
        let mut peak = 0.0f32;
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * gain + lift);
            peak = output.iter().fold(peak, |p, o| p.max(o.abs()));
        }
        if peak > 0.0 {
            block.send_back(&peak.to_le_bytes());
        }
    }
}

fn within(what: &str, mut done: impl FnMut() -> bool) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !done() {
        assert!(std::time::Instant::now() < until, "{what}");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

// An instance as a format makes one, without a host round it.
struct Whole {
    shared: Arc<Shared>,
    keep: Arc<Keep>,
    desk: Desk,
    runner: Runner<Sided>,
}

impl Whole {
    fn new() -> Self {
        let shared = Arc::new(Shared::new(&Spec::of::<Sided>()));
        let keep = Arc::new(Keep::of::<Sided>());
        let desk = Desk::of::<Sided>(&shared, &keep).expect("Sided has a side");
        let mut runner = Runner::<Sided>::joined(48_000.0, 64, desk.common().as_ref());
        runner.keep(keep.clone());
        runner.send_back_to(desk.back().expect("and a ring"));
        Self {
            shared,
            keep,
            desk,
            runner,
        }
    }

    // One block of a steady `level` in, and the last sample out.
    fn block(&mut self, level: f32) -> f32 {
        let mut out = [0.0f32; 64];
        self.runner.run(
            64,
            Transport::default(),
            |_, _, into| into.fill(level),
            |_, _, from| out[..from.len()].copy_from_slice(from),
            |_| {},
        );
        out[63]
    }
}

#[test]
fn what_the_page_tells_a_plugin_s_side_plays_in_the_next_block_and_is_saved() {
    let mut whole = Whole::new();
    assert_eq!(whole.block(1.0), 1.0);
    // The page's own words, by the road an editor uses.
    let page = whole.shared.scope().side().expect("the editor's way in");
    page.hear("5");
    assert_eq!(whole.block(1.0), 5.0, "the very next block");
    assert_eq!(page.said().as_deref(), Some("{\"gain\":5}"));
    // Saved with the project, with no editor needed again.
    let saved = state::save(&Spec::of::<Sided>(), &whole.shared, &whole.keep);
    assert_eq!(state::parts(&saved).get("gain"), Some(&b"5"[..]));
    // What is not its kind of word changes nothing.
    page.hear("{\"something\":\"else\"}");
    assert_eq!(whole.block(1.0), 5.0);
}

#[test]
fn what_only_the_audio_thread_knew_is_sent_back_kept_and_opens_again() {
    let mut whole = Whole::new();
    for level in [0.25, 0.75, 0.5] {
        whole.block(level);
        // Each is heard before the next, so none is dropped here.
        let want = if level == 0.5 { 0.75 } else { level };
        within("the side to hear the block", || {
            whole.keep.get("loudest").as_deref() == Some(want.to_string().as_bytes())
        });
    }
    let spec = Spec::of::<Sided>();
    let saved = state::save(&spec, &whole.shared, &whole.keep);
    drop(whole);
    // Another instance opens the project and has it.
    let other = Whole::new();
    let loaded = state::load(&spec, Sided::adopt, &saved).expect("the kit's own state");
    state::take(&other.shared, &other.keep, loaded);
    assert_eq!(other.keep.get("loudest").as_deref(), Some(&b"0.75"[..]));
}

#[test]
fn the_audio_thread_sends_back_with_nothing_allocated_and_is_never_held_up_when_full() {
    let mut whole = Whole::new();
    whole.block(1.0);
    // Far more blocks than the ring has room for, faster than the
    // side is served: some are heard, the rest are counted, and the
    // audio thread neither waits nor allocates.
    let counted = kit_test::budget::allocations(|| {
        for _ in 0..5_000 {
            whole.block(0.5);
        }
    });
    assert_eq!(counted, 0, "the audio thread allocated or freed");
    // What there was no room for was counted, and the side is told
    // how many: it knows what it missed.
    within("the side to be told what was dropped", || {
        let dropped = whole.keep.get("dropped");
        let dropped = dropped.and_then(|d| String::from_utf8(d).ok()?.parse::<u64>().ok());
        dropped.is_some_and(|dropped| (1..5_000).contains(&dropped))
    });
    assert_eq!(whole.keep.get("loudest").as_deref(), Some(&b"1"[..]));
}

#[test]
fn an_instance_goes_while_its_audio_side_is_still_sending() {
    for _ in 0..20 {
        let mut whole = Whole::new();
        for _ in 0..50 {
            whole.block(0.5);
        }
        // The side's thread is waited for; the audio side, which a
        // host stops first, goes after it here and still has
        // somewhere to send.
        let Whole {
            desk, mut runner, ..
        } = whole;
        drop(desk);
        runner.run(
            64,
            Transport::default(),
            |_, _, into| into.fill(0.5),
            |_, _, _| {},
            |_| {},
        );
    }
}

#[test]
fn the_two_halves_of_an_instance_hold_one_thing_in_common() {
    let mut whole = Whole::new();
    let blocks = |whole: &Whole| {
        let saved = state::save(&Spec::of::<Sided>(), &whole.shared, &whole.keep);
        state::parts(&saved)
            .get("blocks")
            .map(|b| String::from_utf8_lossy(b).into_owned())
    };
    assert_eq!(blocks(&whole), None);
    // The audio thread counts in it, with nothing sent, and the side
    // reads the count.
    for _ in 0..3 {
        whole.block(0.0);
    }
    within("the side to read three blocks", || {
        blocks(&whole).as_deref() == Some("3")
    });
    // The plugin is made again when a host stops and starts it, at
    // another rate say. The side is not, and what they hold in common
    // is still the one thing.
    whole.runner = Runner::<Sided>::joined(96_000.0, 64, whole.desk.common().as_ref());
    whole.runner.keep(whole.keep.clone());
    for _ in 0..2 {
        whole.block(0.0);
    }
    within("the count to go on from where it was", || {
        blocks(&whole).as_deref() == Some("5")
    });
    // A plugin run with no side beside it, as the kit's own checks
    // run one, is joined to nothing and plays.
    let mut alone = Runner::<Sided>::new(48_000.0, 64);
    let mut out = [0.0f32; 64];
    alone.run(
        64,
        Transport::default(),
        |_, _, into| into.fill(1.0),
        |_, _, from| out[..from.len()].copy_from_slice(from),
        |_| {},
    );
    assert_eq!(out[63], 1.0);
}

#[test]
fn what_the_halves_hold_in_common_is_joined_in_every_format() {
    let hosts: Vec<(&str, Box<dyn Stand>)> = vec![
        (
            "VST3",
            Box::new(kit_vst3::testing::Host::load::<Sided>(48_000.0, 64)),
        ),
        (
            "CLAP",
            Box::new(kit_clap::testing::Host::load::<Sided>(48_000.0, 64)),
        ),
    ];
    for (format, mut host) in hosts {
        assert_eq!(host.out(), 1.0, "{format}");
        within(format, || {
            state::parts(&host.save(WHOLE))
                .get("blocks")
                .is_some_and(|b| b != b"0")
        });
    }
}

#[test]
fn a_plugin_with_a_side_is_served_in_every_format() {
    let hosts: Vec<(&str, Box<dyn Stand>)> = vec![
        (
            "VST3",
            Box::new(kit_vst3::testing::Host::load::<Sided>(48_000.0, 64)),
        ),
        (
            "CLAP",
            Box::new(kit_clap::testing::Host::load::<Sided>(48_000.0, 64)),
        ),
    ];
    for (format, mut host) in hosts {
        assert_eq!(host.out(), 1.0, "{format}");
        // What process sent back was heard by the side and kept: it
        // is in what the host saves, a moment later.
        within(format, || {
            state::parts(&host.save(WHOLE)).get("loudest") == Some(&b"1"[..])
        });
        // And it loads back, plays, and the instance goes cleanly.
        let saved = host.save(WHOLE);
        assert!(host.restore(&saved, WHOLE, false), "{format}");
        assert_eq!(host.out(), 1.0, "{format}");
    }
}

#[test]
fn a_setting_a_side_moves_is_told_to_the_host_in_every_format() {
    // Sided's side turns Level to a quarter of its travel when it is
    // sent back a peak of 2. In a VST3 the host is told in the
    // changes a block gives back; in a CLAP it is told a gesture and
    // can ask.
    let mut vst3 = kit_vst3::testing::Host::load::<Sided>(48_000.0, 64);
    let loud = |host: &mut kit_vst3::testing::Host| {
        for ch in 0..2 {
            host.input(ch).fill(2.0);
        }
        host.block(64);
        host.reported()
    };
    let mut told = false;
    within("a VST3 host to be told", || {
        told = told || loud(&mut vst3).contains(&(LEVEL, 0.25));
        told
    });

    let mut clap = kit_clap::testing::Host::load::<Sided>(48_000.0, 64);
    assert_eq!(clap.value(LEVEL), Some(1.0), "as it ships");
    let mut gestured = false;
    within("a CLAP host to be told", || {
        for ch in 0..2 {
            clap.input(ch).fill(2.0);
        }
        clap.block(64);
        // Begun, moved and ended: something a host can undo.
        let sent = clap.sent();
        let has = |out: kit_clap::testing::Out| sent.contains(&out);
        gestured = gestured
            || (has(kit_clap::testing::Out::Begin(LEVEL))
                && has(kit_clap::testing::Out::Value(LEVEL, 0.5))
                && has(kit_clap::testing::Out::End(LEVEL)));
        gestured
    });
    assert_eq!(clap.value(LEVEL), Some(0.5));
}

// Either format's host with a Sided in it.
fn sided() -> [(&'static str, Box<dyn Stand>); 2] {
    [
        (
            "VST3",
            Box::new(kit_vst3::testing::Host::load::<Sided>(48_000.0, 64)),
        ),
        (
            "CLAP",
            Box::new(kit_clap::testing::Host::load::<Sided>(48_000.0, 64)),
        ),
    ]
}

// A project whose side kept a lift, which only the side can put where
// `process` reads it.
fn lifted(lift: &str) -> Vec<u8> {
    let mut parts = Parts::new();
    parts.put("lift", lift.as_bytes());
    parts.put("heard", b"7");
    state::encode_whole(&Spec::of::<Sided>(), &[0.5], &[None], &[], &parts)
}

#[test]
fn a_side_has_what_a_project_kept_before_the_first_block_after_it_opens() {
    // A host that renders opens the project and asks for sound at
    // once. Nothing here waits: a side that heard of the project at
    // its next tick would be a few blocks late, every time.
    for (format, mut host) in sided() {
        for lift in ["2", "0.5", "3"] {
            assert!(host.restore(&lifted(lift), WHOLE, false), "{format}");
            let want = 1.0 + lift.parse::<f32>().unwrap();
            assert_eq!(host.out(), want, "{format}: a lift of {lift}");
        }
    }
}

#[test]
fn a_side_puts_what_it_holds_before_a_save_is_written() {
    // What the audio thread sent before the save is in it too, heard
    // or not when the host asked: the count is never one short.
    for (format, mut host) in sided() {
        for round in 0..30 {
            assert!(host.restore(&lifted("0"), WHOLE, false), "{format}");
            host.out();
            host.out();
            let saved = host.save(WHOLE);
            assert_eq!(
                state::parts(&saved).get("heard"),
                Some(&b"9"[..]),
                "{format}, round {round}: seven before and two since"
            );
        }
    }
}

#[test]
fn what_was_sent_before_a_project_opened_is_not_taken_for_the_new_ones() {
    for (format, mut host) in sided() {
        for round in 0..30 {
            // The last project's, not yet heard as the next one opens.
            host.out();
            assert!(host.restore(&lifted("0"), WHOLE, false), "{format}");
            let saved = host.save(WHOLE);
            assert_eq!(
                state::parts(&saved).get("heard"),
                Some(&b"7"[..]),
                "{format}, round {round}"
            );
        }
    }
}

// The same plugin in two releases: the later has a wider Trim and one
// more choice of Path. It plays its trim, a tenth of it, and louder by
// a thousand where a render takes its full path.
const TRIM: u32 = 31;
const RELEASED: &[Param] = &[
    kit::range(TRIM, "trim", "Trim", "", (-10.0, 10.0, 0.0), "dB"),
    kit::list(32, "path", "Path", "", &["A", "B", "C"], 0),
    kit::render_best(33),
];
const LATER: &[Param] = &[
    kit::range(TRIM, "trim", "Trim", "", (-30.0, 50.0, 0.0), "dB"),
    kit::list(32, "path", "Path", "", &["A", "B", "New", "C", "D"], 0),
    kit::render_best(33),
];

struct Release<const WIDER: bool> {
    rendering: bool,
}

impl<const WIDER: bool> Plugin for Release<WIDER> {
    const INFO: &'static Info = &Info {
        name: "Release",
        clap_id: "dev.kit.release",
        vst3_processor: [0x1515_0001, 0x2626_0002, 0x3737_0003, 0x4848_0004],
        vst3_controller: [0x5959_0005, 0x6a6a_0006, 0x7b7b_0007, 0x8c8c_0008],
        ..*Keeps::INFO
    };
    const PARAMS: &'static [Param] = if WIDER { LATER } else { RELEASED };

    fn new() -> Self {
        Self { rendering: false }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn process(&mut self, block: &mut Block) {
        let best = kit::renders_best(block.choice(2), self.rendering);
        let told = block.value(0) / 10.0 + block.choice(1) as f32 * 10.0;
        for ch in 0..block.outputs() {
            let (_, output) = block.io(ch);
            output.fill(told + if best { 1000.0 } else { 0.0 });
        }
    }
}

#[test]
fn a_project_opens_at_what_it_was_when_a_later_release_has_a_wider_range() {
    type Was = Release<false>;
    type Now = Release<true>;
    let mut values = Spec::of::<Was>().defaults();
    values[0] = RELEASED[0].normalized(6.0);
    values[1] = RELEASED[1].normalized(2.0);
    let mut was = kit_clap::testing::Host::load::<Was>(48_000.0, 64);
    let set = state::encode(&Spec::of::<Was>(), &values);
    assert!(Stand::restore(&mut was, &set, WHOLE, false));
    let saved = Stand::save(&mut was, WHOLE);
    let near = |heard: f32| assert!((heard - 20.6).abs() < 1e-4, "{heard}");
    near(was.out());

    let mut vst3 = kit_vst3::testing::Host::load::<Now>(48_000.0, 64);
    let mut clap = kit_clap::testing::Host::load::<Now>(48_000.0, 64);
    assert!(Stand::restore(&mut vst3, &saved, WHOLE, false));
    assert!(Stand::restore(&mut clap, &saved, WHOLE, false));
    // The third choice is the fourth now, and it is heard as that.
    near(vst3.out() - 10.0);
    near(clap.out() - 10.0);
    // The controller of a VST3 reads it for itself and has the same.
    assert!((LATER[0].plain(vst3.value(TRIM)) - 6.0).abs() < 1e-9);
    assert!((clap.value(TRIM).unwrap() - 6.0).abs() < 1e-9);
}

#[test]
fn a_render_is_at_best_everywhere_while_a_person_says_so_and_as_set_again_after() {
    type Now = Release<true>;
    let mut vst3 = kit_vst3::testing::Host::load::<Now>(48_000.0, 64);
    let mut clap = kit_clap::testing::Host::load::<Now>(48_000.0, 64);
    // As playing, in both.
    let mut values = Spec::of::<Now>().defaults();
    values[2] = 1.0;
    let project = state::encode(&Spec::of::<Now>(), &values);
    assert!(Stand::restore(&mut vst3, &project, WHOLE, false));
    assert!(Stand::restore(&mut clap, &project, WHOLE, false));
    let render = |vst3: &mut kit_vst3::testing::Host, clap: &mut kit_clap::testing::Host| {
        vst3.offline(true);
        clap.offline(true);
        let best = [vst3.out(), clap.out()].map(|heard| heard > 500.0);
        vst3.offline(false);
        clap.offline(false);
        assert!([vst3.out(), clap.out()].iter().all(|heard| *heard < 500.0));
        best
    };
    let (one, other) = (vst3.scope(), clap.scope());
    // Nothing is kept on this machine.
    one.links.keep_in(None);
    other.links.keep_in(None);
    for rule in kit::Rule::ALL {
        one.links.everywhere.set(rule, false);
        other.links.everywhere.set(rule, false);
    }
    assert_eq!(render(&mut vst3, &mut clap), [false, false]);
    // Said in one, as from its window, and heard by the other. Said in
    // both at once, the older word of each could reach the other after
    // its own newer one, and stand until the newer came.
    let said = |on: bool| {
        one.links.rule(kit::Rule::RendersBest, on);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while other.links.everywhere.is_on(kit::Rule::RendersBest) != on {
            assert!(std::time::Instant::now() < until, "never heard: {on}");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    said(true);
    assert_eq!(render(&mut vst3, &mut clap), [true, true]);
    // What each is set to is what is saved and what its host has.
    for bytes in [Stand::save(&mut vst3, WHOLE), Stand::save(&mut clap, WHOLE)] {
        assert_eq!(
            state::decode(&Spec::of::<Now>(), &bytes),
            Some(values.clone())
        );
    }
    assert_eq!((vst3.value(33), clap.value(33)), (1.0, Some(1.0)));

    said(false);
    assert_eq!(render(&mut vst3, &mut clap), [false, false]);
}

// A plugin whose Level goes with something it keeps: `mark`, a word
// for where Level was meant to be. A later release of it means
// something else by "low", and a project saved before then follows.
struct Marked;

impl Plugin for Marked {
    const INFO: &'static Info = &Info {
        name: "Marked",
        clap_id: "dev.kit.marked",
        vst3_processor: [0x1414_0001, 0x2525_0002, 0x3636_0003, 0x4747_0004],
        vst3_controller: [0x5858_0005, 0x6969_0006, 0x7a7a_0007, 0x8b8b_0008],
        ..*Keeps::INFO
    };
    const PARAMS: &'static [Param] = Keeps::PARAMS;

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn reopened(settings: &mut [f64], parts: &Parts) {
        if parts.get("mark") == Some(b"low") {
            settings[0] = 0.125;
        }
    }

    fn process(&mut self, block: &mut Block) {
        let level = block.value(0);
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * level);
        }
    }
}

#[test]
fn a_project_an_earlier_release_saved_is_brought_up_to_this_one_before_anything_reads_it() {
    let saved = |mark: &[u8]| {
        let mut parts = Parts::new();
        parts.put("mark", mark);
        state::encode_whole(&Spec::of::<Marked>(), &[0.5], &[None], &[], &parts)
    };
    let mut vst3 = kit_vst3::testing::Host::load::<Marked>(48_000.0, 64);
    let mut clap = kit_clap::testing::Host::load::<Marked>(48_000.0, 64);
    // (what it kept, where Level is, from 0 to 1, as it is heard)
    for (mark, level) in [(&b"low"[..], 0.125), (b"yours", 0.5)] {
        assert!(Stand::restore(&mut vst3, &saved(mark), WHOLE, false));
        assert!(Stand::restore(&mut clap, &saved(mark), WHOLE, false));
        // The very first block, and what each host is told: in a VST3
        // the controller reads the state for itself, and has the same.
        assert_eq!(vst3.out(), level as f32 * 2.0, "VST3");
        assert_eq!(clap.out(), level as f32 * 2.0, "CLAP");
        assert_eq!(vst3.value(LEVEL), level, "the controller");
        assert_eq!(clap.value(LEVEL), Some(level * 2.0));
        // It is how the project opens and nobody's move: no host is
        // told of an edit, which would mark the project changed.
        assert!(vst3.reported().iter().all(|(id, _)| *id != LEVEL));
        assert!(clap.sent().is_empty());
        // And saved again it is this release's.
        for bytes in [Stand::save(&mut vst3, WHOLE), Stand::save(&mut clap, WHOLE)] {
            assert_eq!(
                state::decode(&Spec::of::<Marked>(), &bytes),
                Some(all(&Spec::of::<Marked>(), level))
            );
        }
    }
}
