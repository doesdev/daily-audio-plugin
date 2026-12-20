//! A plugin that keeps more with a project than its settings, loaded
//! through each format the way a host loads it. One set of cases for
//! both: a project must not open differently by the format it was
//! saved from.

use kit::state::{self, Adopt};
use kit::{Adopted, Block, Built, Info, Keep, Param, Parts, Plugin, Role, Runner, Spec, range};
use kit::{Transport, meter};
use std::sync::Arc;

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
    state::encode_whole(&spec(), &[0.25], &[Some(21)], &[0], parts)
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
    let settings = state::encode(&spec(), &[0.25]).len();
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
        assert_eq!(loaded.values, [0.25], "{format}");
        assert_eq!(loaded.learnt, [Some(74)], "{format}");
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
