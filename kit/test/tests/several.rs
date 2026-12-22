//! More than one plugin in one library: an instrument and an effect
//! built on the same engine, say. What each format's factory tells a
//! host of them, and that each can be made by its own name.

use kit::{Block, Info, Param, Plugin, Role, list, range};
use std::ffi::{CStr, CString};

const SETTINGS: &[Param] = &[
    range(10, "level", "Level", "", (0.0, 2.0, 1.0), ""),
    list(11, "mode", "Mode", "", &["One", "Two"], 0),
];

// The engine as an instrument.
struct Voice;

// The same engine as an effect: the same settings, and so one
// controller class for the two in a VST3.
struct Line;

// A third thing in the same library with settings of its own.
struct Other;

const SHARED: [u32; 4] = [0xc0c0_0001, 0xc0c0_0002, 0xc0c0_0003, 0xc0c0_0004];

const fn info(name: &'static str, clap_id: &'static str, n: u32, role: Role) -> Info {
    Info {
        name,
        vendor: "kit",
        url: "https://example.invalid",
        description: "One of several in a library",
        version: "0.1.0",
        clap_id,
        vst3_processor: [0xa0a0_0000 + n, 2, 3, 4],
        vst3_controller: SHARED,
        role,
        audio_in: match role {
            Role::Effect => 2,
            Role::Instrument => 0,
        },
        audio_out: 2,
        midi_in: matches!(role, Role::Instrument),
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    }
}

macro_rules! plain {
    ($plugin:ty, $info:expr, $params:expr) => {
        impl Plugin for $plugin {
            const INFO: &'static Info = &$info;
            const PARAMS: &'static [Param] = $params;

            fn new() -> Self {
                Self
            }

            fn prepare(&mut self, _rate: f32, _max_block: usize) {}

            fn process(&mut self, block: &mut Block) {
                for ch in 0..block.outputs() {
                    block.io(ch).1.fill(0.0);
                }
            }
        }
    };
}

plain!(
    Voice,
    info("Voice", "dev.kit.voice", 1, Role::Instrument),
    SETTINGS
);
plain!(
    Line,
    info("Line", "dev.kit.line", 2, Role::Effect),
    SETTINGS
);
plain!(
    Other,
    Info {
        vst3_controller: [0xd0d0_0001, 2, 3, 4],
        ..info("Other", "dev.kit.other", 3, Role::Effect)
    },
    &[range(20, "depth", "Depth", "", (0.0, 1.0, 0.5), "")]
);

#[test]
fn a_vst3_library_lists_each_plugin_s_audio_side_and_a_shared_controller_once() {
    use kit_vst3::listed;
    let classes = kit_vst3::testing::classes_of(vec![listed::<Voice>(), listed::<Line>()]);
    let told: Vec<(&str, &str)> = classes
        .iter()
        .map(|(name, category, _)| (name.as_str(), category.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            ("Voice", "Audio Module Class"),
            ("Line", "Audio Module Class"),
            // One controller for the two, named for the first.
            ("Voice", "Component Controller Class"),
        ]
    );
    assert_eq!(classes[2].2, SHARED);

    // A third with a controller of its own adds its two classes.
    let three = vec![listed::<Voice>(), listed::<Line>(), listed::<Other>()];
    let classes = kit_vst3::testing::classes_of(three);
    let names: Vec<&str> = classes.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(names, ["Voice", "Line", "Other", "Voice", "Other"]);

    // And a library of one is as it always was.
    let alone = kit_vst3::testing::classes_of(vec![listed::<Other>()]);
    assert_eq!(alone.len(), 2);
}

// One controller answers for every plugin that names it, so they must
// have the same settings: a host would otherwise be shown the wrong
// ones for one of them.
struct Astray;
plain!(
    Astray,
    info("Astray", "dev.kit.astray", 4, Role::Effect),
    &[range(20, "depth", "Depth", "", (0.0, 1.0, 0.5), "")]
);

#[test]
#[should_panic(expected = "share a controller and not their settings")]
fn plugins_that_share_a_controller_and_not_their_settings_are_refused() {
    use kit_vst3::listed;
    kit_vst3::testing::classes_of(vec![listed::<Voice>(), listed::<Astray>()]);
}

#[test]
fn each_plugin_in_a_library_still_conforms_alone_in_both_formats() {
    kit_vst3::testing::conforms::<Voice>();
    kit_vst3::testing::conforms::<Line>();
    kit_clap::testing::conforms::<Voice>();
    kit_clap::testing::conforms::<Line>();
}

#[test]
fn a_clap_library_lists_each_plugin_and_makes_the_one_a_host_names() {
    use kit_clap::{count, create_named, descriptor_at, listed};
    let list = [listed::<Voice>(), listed::<Line>(), listed::<Other>()];
    assert_eq!(count(&list), 3);
    let id_at = |index: u32| {
        let raw = descriptor_at(&list, index);
        (!raw.is_null()).then(|| unsafe { CStr::from_ptr((*raw).id) }.to_str().unwrap())
    };
    assert_eq!(id_at(0), Some("dev.kit.voice"));
    assert_eq!(id_at(1), Some("dev.kit.line"));
    assert_eq!(id_at(2), Some("dev.kit.other"));
    assert_eq!(id_at(3), None);

    let host = kit_clap::testing::no_host();
    for (index, id) in ["dev.kit.voice", "dev.kit.line", "dev.kit.other"]
        .iter()
        .enumerate()
    {
        let name = CString::new(*id).unwrap();
        let plugin = unsafe { create_named(&list, &host, name.as_ptr()) };
        assert!(!plugin.is_null(), "{id}");
        // It is the one asked for: its descriptor is that plugin's.
        let made = unsafe { &*plugin };
        assert_eq!(made.desc, descriptor_at(&list, index as u32), "{id}");
        unsafe { made.destroy.expect("destroy")(plugin) };
    }
    // A name that is none of them, no name and no host: nothing.
    let stranger = CString::new("dev.kit.stranger").unwrap();
    assert!(unsafe { create_named(&list, &host, stranger.as_ptr()) }.is_null());
    assert!(unsafe { create_named(&list, &host, std::ptr::null()) }.is_null());
    let voice = CString::new("dev.kit.voice").unwrap();
    assert!(unsafe { create_named(&list, std::ptr::null(), voice.as_ptr()) }.is_null());
}

// The entry points themselves, as a library that names three plugins
// has them: what a host finds when it opens the file.
kit_vst3::export!(Voice, Line, Other);
kit_clap::export!(Voice, Line, Other);

#[test]
fn the_entry_points_of_a_library_that_names_several_list_them_all() {
    use kit_clap::sys::factory::plugin_factory::{CLAP_PLUGIN_FACTORY_ID, clap_plugin_factory};
    assert!(
        !GetPluginFactory().is_null(),
        "a VST3 host is given a factory"
    );

    let entry = &__kit_clap::clap_entry;
    let factory =
        unsafe { entry.get_factory.expect("get_factory")(CLAP_PLUGIN_FACTORY_ID.as_ptr()) };
    let factory = unsafe { &*(factory as *const clap_plugin_factory) };
    assert_eq!(
        unsafe { factory.get_plugin_count.expect("count")(factory) },
        3
    );
    let ids: Vec<&str> = (0..3)
        .map(|index| {
            let raw = unsafe { factory.get_plugin_descriptor.expect("descriptor")(factory, index) };
            unsafe { CStr::from_ptr((*raw).id) }.to_str().unwrap()
        })
        .collect();
    assert_eq!(ids, ["dev.kit.voice", "dev.kit.line", "dev.kit.other"]);
    let host = kit_clap::testing::no_host();
    let line = CString::new("dev.kit.line").unwrap();
    let plugin = unsafe { factory.create_plugin.expect("create")(factory, &host, line.as_ptr()) };
    assert!(!plugin.is_null());
    assert_eq!(
        unsafe { CStr::from_ptr((*(*plugin).desc).id) }.to_str(),
        Ok("dev.kit.line")
    );
    unsafe { (*plugin).destroy.expect("destroy")(plugin) };
}

// An instrument that listens: it is sung into and plays notes.
struct Sung;
plain!(
    Sung,
    Info {
        audio_in: 2,
        midi_out: true,
        vst3_controller: [0xd0d0_0005, 2, 3, 4],
        ..info("Sung", "dev.kit.sung", 5, Role::Instrument)
    },
    SETTINGS
);

#[test]
fn an_instrument_that_listens_is_told_to_a_host_as_one_with_a_sidechain() {
    kit_vst3::testing::conforms::<Sung>();
    kit_clap::testing::conforms::<Sung>();
}
