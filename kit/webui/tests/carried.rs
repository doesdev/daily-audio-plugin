//! A preset's parts through a real webview: from the page's word to
//! the file, and back from the file to the plugin's side.
#![cfg(windows)]

use kit::{
    Asset, Block, Carries, Hand, Info, Keep, Param, Parts, Plugin, Role, Shared, Spec, range,
};
use kit_webui::Panel;
use kit_webui::testing::{HostWindow, pump};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Pattern;

struct Holds;

impl kit::Side for Holds {
    fn hear(&mut self, message: &str, hand: &Hand) {
        hand.keep().put("pattern", message.as_bytes());
        hand.keep().put("learned", b"of this song");
    }

    fn given(&mut self, parts: &Parts, hand: &Hand) {
        let given = parts.get("pattern").unwrap_or_default();
        hand.keep().put("pattern", given);
        hand.say(std::str::from_utf8(given).unwrap());
    }
}

impl Plugin for Pattern {
    const INFO: &'static Info = &Info {
        name: "Carried test",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Holds a pattern",
        version: "0.1.0",
        clap_id: "dev.kit.carried-test",
        vst3_processor: [1, 2, 3, 11],
        vst3_controller: [5, 6, 7, 11],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(10, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "")];
    const CARRIES: Option<Carries> = Some(Carries {
        takes: |name, _| name == "pattern",
        words: |parts| String::from_utf8_lossy(parts.get("pattern").unwrap_or_default()).into(),
    });
    const ASSETS: &'static [Asset] = &[(
        "/main.js",
        "text/javascript",
        "import { mount, auto, tellSide, onSide } from './kit/kit.js'\n\
         mount(auto)\n\
         window.heard = []\n\
         onSide((said) => window.heard.push(said))\n\
         window.tell = tellSide\n\
         window.post = (msg) => window.ipc.postMessage(JSON.stringify(msg))\n\
         window.files = () => (window.kit.store.get().files ?? [])\n\
           .map(({ name, holds }) => `${name}: ${holds}`).join()\n",
    )];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}

    fn side() -> Option<Box<dyn kit::Side>> {
        Some(Box::new(Holds))
    }
}

// A home of this test's own, so that no preset or choice of whoever
// runs it is read or written. The host's list of presets starts at
// nothing shown, which leaves the documents folder alone.
fn home() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-webui-carried-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for name in ["APPDATA", "LOCALAPPDATA"] {
        unsafe { std::env::set_var(name, &dir) };
    }
    dir
}

fn eval(panel: &Panel, js: &str) -> Option<String> {
    let out = Arc::new(Mutex::new(None));
    let slot = out.clone();
    if !panel.eval(js, move |said| *slot.lock().unwrap() = Some(said)) {
        return None;
    }
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        pump(10);
        if let Some(said) = out.lock().unwrap().take() {
            return Some(said);
        }
    }
    None
}

#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn a_preset_is_saved_with_what_it_carries_and_gives_it_back() {
    let home = home();
    let spec = Spec::of::<Pattern>();
    let shared = Arc::new(Shared::new(&spec));
    let keep = Arc::new(Keep::of::<Pattern>());
    let desk = kit::Desk::of::<Pattern>(&shared, &keep).expect("a side");
    let window = HostWindow::open();
    let values: Rc<[Cell<f64>]> = Rc::new([Cell::new(0.5)]);
    let panel = Panel::open(
        spec,
        |_| None,
        window.hwnd(),
        (480, 300),
        values,
        Rc::new(|_| ()),
        Box::new(|| ()),
    )
    .expect("a panel");
    let link = Rc::new(RefCell::new(Some(shared.scope())));
    panel.side(link.clone());
    panel.hear(kit_webui::feed::learner(spec, link));

    let within = |js: &str, want: &str| {
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            let got = eval(&panel, js);
            if got.as_deref() == Some(want) {
                return;
            }
            assert!(Instant::now() < until, "{js}: {got:?}, not {want}");
        }
    };
    let does = |js: &str| eval(&panel, js).expect("said to the page");
    let kept = |want: &[u8]| {
        assert_eq!(keep.parts().get("pattern"), Some(want));
        assert_eq!(keep.parts().get("learned"), Some(&b"of this song"[..]));
    };
    within("document.getElementById('app').dataset.ready", "\"true\"");

    // What the page holds is a name and a few words: the pattern goes
    // from the side to the file.
    does("window.tell('one')");
    does("window.post({ type: 'preset-save', name: 'First', values: {} })");
    within("window.files()", r#""First: \"one\"""#);

    // And from the file to the side, which says what came of it. What
    // the plugin does not carry in a preset stays as it was.
    does("window.tell('two')");
    kept(b"\"two\"");
    does("window.post({ type: 'preset-give', from: { own: 'First' } })");
    within("window.heard.join()", "\"one\"");
    kept(b"\"one\"");

    // Deleted and brought back, it still has it.
    does("window.tell('three')");
    does("window.post({ type: 'preset-delete', name: 'First' })");
    within("window.files()", "\"\"");
    does("window.post({ type: 'preset-back', name: 'First' })");
    within("window.files()", r#""First: \"one\"""#);

    // One that is not there is refused, and nothing is touched.
    does("window.post({ type: 'preset-give', from: { own: 'Second' } })");
    within("window.kit.store.get().refused", "1");
    kept(b"\"three\"");

    drop(panel);
    drop(desk);
    // The webview lets go of its files a moment after it has closed.
    let until = Instant::now() + Duration::from_secs(5);
    while std::fs::remove_dir_all(&home).is_err() && Instant::now() < until {
        pump(100);
    }
}
