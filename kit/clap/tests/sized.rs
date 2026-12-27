//! A window opens at the size its plugin's was last left at, through
//! a real webview in a hidden window and a home of this test's own.
#![cfg(windows)]

use kit::{Block, Info, Param, Plugin, Role, range};
use kit_clap::testing::Host;
use std::path::PathBuf;

struct Gain;

impl Plugin for Gain {
    const INFO: &'static Info = &Info {
        name: "Sized gain",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Louder or quieter",
        version: "0.1.0",
        clap_id: "dev.kit.sized-gain",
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
    let dir = std::env::temp_dir().join(format!("kit-clap-sized-{}", std::process::id()));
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

#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn a_window_opens_as_large_as_the_last_one_was_left() {
    let home = home();
    let host = Host::load::<Gain>(48000.0, 64);
    let standard = kit::opens_at(Gain::INFO.size);
    assert_eq!(host.open_window(None), standard);
    // Opened and shut and never dragged, it leaves nothing.
    let kept = kit_webui::choices::file().expect("a file");
    assert!(kept.starts_with(&home) && !kept.exists());

    // Shut the moment it was dragged, as large as it was then.
    assert_eq!(host.open_window(Some((640, 420))), standard);
    drop(host);
    let another = Host::load::<Gain>(48000.0, 64);
    assert_eq!(another.open_window(None), (640, 420));
    drop(another);
    let _ = std::fs::remove_dir_all(&home);
}
