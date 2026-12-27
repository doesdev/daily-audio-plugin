//! A file let go of on an editor, through a real webview: read by the
//! page, taken apart by the plugin's side and kept with the project.
#![cfg(windows)]

use kit::{Asset, Block, Info, Keep, Param, Plugin, Role, Shared, Spec, range};
use kit_sound::{CARRIES, Sound, Sounds};
use kit_webui::Panel;
use kit_webui::testing::{HostWindow, drop_file, pump};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Takes;

impl Plugin for Takes {
    const INFO: &'static Info = &Info {
        name: "Dropped test",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Takes a sound",
        version: "0.1.0",
        clap_id: "dev.kit.dropped-test",
        vst3_processor: [1, 2, 3, 12],
        vst3_controller: [5, 6, 7, 12],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (780, 560),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(10, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "")];
    const CARRIES: Option<kit::Carries> = Some(CARRIES);
    const ASSETS: &'static [Asset] = &[(
        "/main.js",
        "text/javascript",
        "import { mount, glass, header, sheet, foot } from './kit/kit.js'\n\
         import { soundOf, soundPick } from './kit/sound.js'\n\
         mount((ui) => [glass(header(ui)),\n\
           sheet(foot(ui, soundPick(ui, window.sound = soundOf(ui))))])\n",
    )];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}

    fn side() -> Option<Box<dyn kit::Side>> {
        Some(Box::new(Sounds::new()))
    }
}

// A home of this test's own, so that no preset or choice of whoever
// runs it is read or written. The host's list of presets starts at
// nothing shown, which leaves the documents folder alone.
fn home() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-webui-dropped-{}", std::process::id()));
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

// Half a second of a falling tone at 440 Hz, at 44.1 kHz, as a WAV.
fn wav() -> Vec<u8> {
    let (rate, n) = (44_100u32, 22_050u32);
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + 2 * n).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(rate.to_le_bytes());
    out.extend((2 * rate).to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend((2 * n).to_le_bytes());
    for i in 0..n {
        let t = f64::from(i) / f64::from(rate);
        let x = (-9.0 * t).exp() * (std::f64::consts::TAU * 440.0 * t).sin();
        out.extend(((x * 20_000.0) as i16).to_le_bytes());
    }
    out
}

// Has a file dropped on an editor by `drops`, and holds what comes of
// it to being that file.
fn takes(drops: impl Fn(&Panel, &HostWindow, &Path)) {
    let home = home();
    let file = home.join("A tone.wav");
    std::fs::create_dir_all(&home).expect("a folder");
    std::fs::write(&file, wav()).expect("a file");
    let spec = Spec::of::<Takes>();
    let shared = Arc::new(Shared::new(&spec));
    let keep = Arc::new(Keep::of::<Takes>());
    let desk = kit::Desk::of::<Takes>(&shared, &keep).expect("a side");
    let window = HostWindow::open();
    let values: Rc<[Cell<f64>]> = Rc::new([Cell::new(0.5)]);
    let panel = Panel::open(
        spec,
        |_| None,
        window.hwnd(),
        (780, 560),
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
    within("document.getElementById('app').dataset.ready", "\"true\"");
    // The page has asked its side what there is, and been told.
    within("window.sound.starters().length", "6");
    drops(&panel, &window, &file);
    within("window.sound.card()?.name", "\"A tone\"");

    let kept = Sound::kept(&keep.parts()).expect("it is kept with the project");
    assert_eq!(kept.name, "A tone");
    assert!(kept.body.pitched);
    assert!(
        (kept.body.root_hz - 440.0).abs() < 0.5,
        "{}",
        kept.body.root_hz
    );
    assert!((kept.long() / kit_sound::RATE - 0.5).abs() < 0.01);

    drop(panel);
    drop(desk);
    // The webview lets go of its files a moment after it has closed.
    let until = Instant::now() + Duration::from_secs(5);
    while std::fs::remove_dir_all(&home).is_err() && Instant::now() < until {
        pump(100);
    }
}

#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn a_file_let_go_of_on_an_editor_is_kept_with_the_project() {
    takes(|panel, _, file| {
        let bytes = std::fs::read(file).expect("the file");
        let js = format!(
            "(() => {{
               const dataTransfer = new DataTransfer()
               dataTransfer.items.add(
                 new File([Uint8Array.from({bytes:?})], 'A tone.wav'))
               document.querySelector('.kit-glass').dispatchEvent(
                 new DragEvent('drop', {{ bubbles: true, cancelable: true, dataTransfer }}))
             }})()"
        );
        eval(panel, &js).expect("said to the page");
    });
}

// The same by the system's own drag, which is what a file from a folder
// or from a host's browser comes by. It shows a window under the
// pointer for a few seconds, wherever that is, so it is run by hand:
// `DAP_DROP=1 cargo test -p kit-webui --test dropped -- --ignored`.
#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn a_file_the_system_drops_is_the_same() {
    if std::env::var_os("DAP_DROP").is_none() {
        println!("skipped: set DAP_DROP to have a window shown under the pointer");
        return;
    }
    takes(|_, window, file| assert!(drop_file(window, file), "it was not taken"));
}
