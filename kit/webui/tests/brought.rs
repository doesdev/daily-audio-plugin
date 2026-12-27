//! A page a product brings, in a real webview: the editor scales it to
//! its window, and the kit's tools work on it.
#![cfg(windows)]

use kit::{Asset, Block, Info, Param, Plugin, Role, Shared, Spec, range};
use kit_webui::Panel;
use kit_webui::testing::{HostWindow, pump};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Lanes;

impl Plugin for Lanes {
    const INFO: &'static Info = &Info {
        name: "Brought test",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Has a page of its own",
        version: "0.1.0",
        clap_id: "dev.kit.brought-test",
        vst3_processor: [1, 2, 3, 12],
        vst3_controller: [5, 6, 7, 12],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (960, 600),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(10, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "")];
    // Laid out for half the window it is opened in.
    const ASSETS: &'static [Asset] = &[
        (
            "/index.html",
            "text/html",
            "<!doctype html><html><head>\
             <link rel=\"stylesheet\" href=\"kit/look.css\">\
             <link rel=\"stylesheet\" href=\"kit/kit.css\">\
             <style>html, body { margin: 0; height: 100% }\
             main { height: 100% } #mark { width: 100px; height: 50px }</style>\
             </head><body><main id=\"app\"><header></header><div id=\"mark\"></div></main>\
             <script type=\"module\" src=\"main.js\"></script></body></html>",
        ),
        (
            "/main.js",
            "text/javascript",
            "import { attach, bar, presets, tools, value } from './kit/kit.js'\n\
             const app = document.getElementById('app')\n\
             const head = app.querySelector('header')\n\
             attach({ size: [480, 300], under: head, pieces: (ui) => {\n\
               head.append(bar(presets(ui), ...tools(ui)))\n\
               app.append(value(ui.p.gain, { ui }))\n\
               window.ui = ui\n\
               app.dataset.ready = 'true'\n\
             } })\n",
        ),
    ];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}
}

// A home of this test's own, so that no preset or choice of whoever
// runs it is read or written.
fn home() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-webui-brought-{}", std::process::id()));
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
fn a_page_a_product_brings_is_scaled_to_its_window_and_has_the_kits_tools() {
    let home = home();
    let spec = Spec::of::<Lanes>();
    let shared = Arc::new(Shared::new(&spec));
    let window = HostWindow::open();
    let values: Rc<[Cell<f64>]> = Rc::new([Cell::new(0.5)]);
    let said = Rc::new(RefCell::new(Vec::new()));
    let heard = said.clone();
    let panel = Panel::open(
        spec,
        |_| None,
        window.hwnd(),
        (960, 600),
        values,
        Rc::new(move |act| heard.borrow_mut().push(format!("{act:?}"))),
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
    within("document.getElementById('app').dataset.ready", "\"true\"");

    // Zoomed, the page sees that much less room: what it was made for.
    let room = "[window.innerWidth, window.innerHeight].join()";
    within(room, "\"480,300\"");
    // The window half as large again, of the same shape: scaled with it,
    // so the page is laid out in the room it was made for.
    panel.resize((1440, 900), None);
    within(room, "\"480,300\"");
    // Wider than it was made for: it has the rest to lay out in.
    panel.resize((1920, 600), None);
    within(room, "\"960,300\"");

    // A setting moved by a piece of the kit's reaches the host as one
    // gesture, and undo in the page's own head takes it back.
    said.borrow_mut().clear();
    within(
        "(() => { const { gain } = window.ui.p; gain.begin(); gain.move(0.75); gain.end(); \
         return gain.value })()",
        "0.75",
    );
    within(
        "(() => { document.querySelector('header .kit-undo').click(); \
         return window.ui.p.gain.value })()",
        "0.5",
    );
    let said = said.borrow();
    for want in ["Begin(0)", "Set(0, 0.75)", "End(0)", "Set(0, 0.5)"] {
        assert!(said.iter().any(|one| one == want), "{want} of {said:?}");
    }

    drop(panel);
    // The webview lets go of its files a moment after it has closed.
    let until = Instant::now() + Duration::from_secs(5);
    while std::fs::remove_dir_all(&home).is_err() && Instant::now() < until {
        pump(100);
    }
}
