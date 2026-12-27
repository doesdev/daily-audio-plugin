//! What a VST3 host's save leaves of what each song used
//! (`docs/decisions/0022`).

use kit::{Block, Info, Param, Plugin, Role, range};
use kit_vst3::testing::Host;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};

struct Gain;

impl Plugin for Gain {
    const INFO: &'static Info = &Info {
        name: "Gain",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Louder or quieter",
        version: "0.1.0",
        clap_id: "dev.kit.gain",
        vst3_processor: [0x1111_0001, 0x2222_0002, 0x3333_0003, 0x4444_0004],
        vst3_controller: [0x5555_0005, 0x6666_0006, 0x7777_0007, 0x8888_0008],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(10, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "")];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}
}

// A home of this test's own. The one test in this file sets it before
// anything else runs, and no plugin here can reach the real one.
fn home() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-vst3-songs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for name in [
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "HOME",
    ] {
        unsafe { std::env::set_var(name, &dir) };
    }
    dir
}

fn files(dir: &Path) -> Vec<String> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut all: Vec<String> = all
        .map(|entry| entry.path())
        .flat_map(|path| match path.is_dir() {
            true => files(&path),
            false => vec![path.to_string_lossy().replace('\\', "/")],
        })
        .collect();
    all.sort();
    all
}

/// What a page could undo is the project's, and in no preset nor in
/// what is kept of what a song used.
#[track_caller]
fn undone_is_saved_with_the_project_alone(host: &Host, preset: impl Fn() -> Vec<u8>) {
    let plain = host.save();
    let spec = kit::Spec::of::<Gain>();
    let mut parts = kit::Parts::new();
    parts.put("kit.steps", br#"{"slot":"B"}"#);
    let opened = kit::state::encode_whole(&spec, &spec.defaults(), &[], &[], &parts);
    assert!(host.restore(&opened));
    let has = |bytes: &[u8]| kit::state::parts(bytes).get("kit.steps").is_some();
    assert!(has(&host.save()));
    assert_eq!(preset(), plain);
}

#[test]
fn a_project_saved_keeps_what_it_used_and_a_preset_saved_does_not() {
    let home = home();
    let at = |place: &str| {
        let all = files(&home);
        assert_eq!(all.len(), 1, "{all:?}");
        assert!(all[0].ends_with(place), "{all:?}");
    };
    let host = Host::load::<Gain>(48000.0, 64);
    host.name_track("Bass");
    // A host that says nothing, one that saves a default or a preset,
    // and one that gives a file that is no project's.
    let plain = host.save();
    host.save_said(Some("Default"), "C:/Songs/Slow Water.cpr");
    host.save_said(None, "C:/Presets/Warm.vstpreset");
    let said = host.save_said(Some("Project"), "C:/Songs/notes.txt");
    assert_eq!(said, plain, "what is saved must not change with who asks");
    drop(host);
    assert!(files(&home).is_empty(), "{:?}", files(&home));
    let host = Host::load::<Gain>(48000.0, 64);
    undone_is_saved_with_the_project_alone(&host, || {
        host.save_said(None, "C:/Presets/Warm.vstpreset")
    });
    drop(host);
    let _ = std::fs::remove_dir_all(&home);

    let host = Host::load::<Gain>(48000.0, 64);
    host.name_track("Bass");
    // As a path is written on the system this is on.
    let project = format!("Songs{MAIN_SEPARATOR}Slow Water.cpr");
    host.save_said(Some("Project"), &project);
    // Waited for as the library goes, so it is there at once.
    drop(host);
    at("Songs/Slow Water/Bass/Gain.vstpreset");

    // One that Kit Chain holds is marked as inside another: what holds
    // it has it as well.
    let marked = || {
        let bytes = files(&home)
            .into_iter()
            .map(|at| std::fs::read(at).unwrap());
        let has = |file: &Vec<u8>| file.windows(9).any(|part| part == b"DapWithin");
        bytes.filter(has).count()
    };
    assert_eq!(marked(), 0);
    let host = Host::load_in::<Gain>("Daily Audio Plugin", 48000.0, 64);
    host.save_said(Some("Project"), &project);
    drop(host);
    assert_eq!(marked(), 1);
    let _ = std::fs::remove_dir_all(&home);
}
