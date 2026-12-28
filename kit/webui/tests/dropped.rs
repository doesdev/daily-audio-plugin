//! A file let go of on an editor, through a real webview: read by the
//! page, taken apart by the plugin's side and kept with the project.
#![cfg(windows)]

use kit::{Asset, Block, Info, Keep, Param, Plugin, Role, Shared, Spec, range};
use kit_sound::{CARRIES, Sound, Sounds};
use kit_webui::Panel;
use kit_webui::testing::{HostWindow, drop_file, pump};
use serde_json::json;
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
    wav_at(440.0)
}

fn wav_at(hz: f64) -> Vec<u8> {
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
        let x = (-9.0 * t).exp() * (std::f64::consts::TAU * hz * t).sin();
        out.extend(((x * 20_000.0) as i16).to_le_bytes());
    }
    out
}

fn within(panel: &Panel, js: &str, want: &str) {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let got = eval(panel, js);
        if got.as_deref() == Some(want) {
            return;
        }
        assert!(Instant::now() < until, "{js}: {got:?}, not {want}");
    }
}

// Opens an editor that takes a sound, with a file by it, for `then`.
fn editor(then: impl Fn(&Panel, &HostWindow, &Path, &Keep)) {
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

    within(
        &panel,
        "document.getElementById('app').dataset.ready",
        "\"true\"",
    );
    // The page has asked its side what there is, and been told.
    within(&panel, "window.sound.starters().length", "6");
    then(&panel, &window, &file, &keep);

    drop(panel);
    drop(desk);
    // The webview lets go of its files a moment after it has closed.
    let until = Instant::now() + Duration::from_secs(5);
    while std::fs::remove_dir_all(&home).is_err() && Instant::now() < until {
        pump(100);
    }
}

// Has a file dropped on an editor by `drops`, and holds what comes of
// it to being that file.
fn takes(drops: impl Fn(&Panel, &HostWindow, &Path)) {
    editor(|panel, window, file, keep| {
        drops(panel, window, file);
        within(panel, "window.sound.card()?.name", "\"A tone\"");

        let kept = Sound::kept(&keep.parts()).expect("it is kept with the project");
        assert_eq!(kept.name, "A tone");
        assert!(kept.body.pitched);
        assert!(
            (kept.body.root_hz - 440.0).abs() < 0.5,
            "{}",
            kept.body.root_hz
        );
        assert!((kept.long() / kit_sound::RATE - 0.5).abs() < 0.01);
    });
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

// Seventy seconds of a tap every half second, each a tone higher than
// the one before for a minute: some eight megabytes to the side.
#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn a_minute_of_a_longer_file_is_held_and_another_part_of_it_played() {
    editor(|panel, _, _, keep| {
        let js = "(() => {
          const [rate, long] = [44100, 70]
          const view = new DataView(new ArrayBuffer(44 + 2 * rate * long))
          const word = (at, s) => [...s].forEach((c, k) =>
            view.setUint8(at + k, c.charCodeAt(0)))
          word(0, 'RIFF'); view.setUint32(4, view.byteLength - 8, true)
          word(8, 'WAVEfmt '); view.setUint32(16, 16, true)
          view.setUint16(20, 1, true); view.setUint16(22, 1, true)
          view.setUint32(24, rate, true); view.setUint32(28, 2 * rate, true)
          view.setUint16(32, 2, true); view.setUint16(34, 16, true)
          word(36, 'data'); view.setUint32(40, 2 * rate * long, true)
          for (let i = 0; i < rate * long; i++) {
            const tap = Math.floor(i / rate * 2)
            const t = i / rate - tap / 2
            view.setInt16(44 + 2 * i, 20000 * Math.exp(-12 * t) *
              Math.sin(2 * Math.PI * (400 + 10 * tap) * t), true)
          }
          window.sound.take(new File([view.buffer], 'Taps.wav'))
        })()";
        let begun = Instant::now();
        eval(panel, js).expect("said to the page");
        within(panel, "window.sound.file()?.seconds", "60");
        println!("a minute held after {:.1?}", begun.elapsed());
        let root = || Sound::kept(&keep.parts()).expect("a sound").body.root_hz;
        assert!((root() - 400.0).abs() < 2.0 || (root() - 410.0).abs() < 2.0);

        // The hundredth tap, fifty seconds in.
        let begun = Instant::now();
        eval(panel, "window.sound.part({ from: 50, long: 0.45 })").expect("said");
        within(panel, "window.sound.parting()", "false");
        println!("another part of it after {:.1?}", begun.elapsed());
        within(panel, "window.sound.file().from", "50");
        assert!((root() - 1400.0).abs() < 2.0, "{}", root());
    });
}

// The side names a file in the folder and the page has it to read, by
// the window; and says nothing it was not told. Where the first file is
// comes from the window too, which here is said for it: a webview knows
// the place only of a file that a person's own drag or dialog gave it.
#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn the_next_file_in_a_folder_is_read_by_the_page_and_played() {
    editor(|panel, _, file, keep| {
        let next = file.with_file_name("B tone.wav");
        std::fs::write(&next, wav_at(660.0)).expect("a file");
        panel.came(file);
        let bytes = std::fs::read(file).expect("the file");
        let js = format!("window.sound.take(new File([Uint8Array.from({bytes:?})], 'A tone.wav'))");
        eval(panel, &js).expect("said to the page");
        within(panel, "window.sound.among()?.next", "\"B tone.wav\"");

        eval(panel, "window.sound.step(1)").expect("said to the page");
        within(panel, "window.sound.card()?.name", "\"B tone\"");
        within(panel, "window.sound.among()?.at", "2");
        let kept = Sound::kept(&keep.parts()).expect("it is kept with the project");
        assert!((kept.body.root_hz - 660.0).abs() < 0.5);

        // Nothing is there to be read but what was named last.
        let other = "fetch('/given/7').then(({ status }) => { window.got = status })";
        eval(panel, other).expect("said to the page");
        within(panel, "window.got", "404");

        // One that has gone since is said to have, and nothing changes.
        std::fs::remove_file(file).expect("gone");
        eval(panel, "window.sound.step(-1)").expect("said to the page");
        let gone = "\"A tone.wav is not there any more\"";
        within(panel, "window.sound.trouble()", gone);
        within(panel, "window.sound.card()?.name", "\"B tone\"");
    });
}

// A file of a person's own, let go of on the page: the webview's own
// tools drag it, so no pointer is moved and nothing else can be under
// it. Where it is is asked of nobody here, so it is the webview's word.
#[test]
#[ignore = "opens a WebView2; npm run check runs it on Windows"]
fn the_webview_says_where_a_file_let_go_of_is() {
    editor(|panel, _, file, _| {
        std::fs::write(file.with_file_name("B tone.wav"), wav_at(660.0)).expect("a file");
        let data = json!({ "items": [], "files": [file], "dragOperationsMask": 1 });
        for kind in ["dragEnter", "dragOver", "drop"] {
            let about = json!({ "type": kind, "x": 200, "y": 200, "data": data });
            assert!(
                panel.tools("Input.dispatchDragEvent", &about),
                "{kind} was refused"
            );
            pump(50);
        }
        within(panel, "window.sound.card()?.name", "\"A tone\"");
        within(panel, "window.sound.among()?.next", "\"B tone.wav\"");
    });
}

// A file let go of, by the system's own drag, which is what a file from a folder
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
    editor(|panel, window, file, _| {
        std::fs::write(file.with_file_name("B tone.wav"), wav_at(660.0)).expect("a file");
        assert!(drop_file(window, file), "it was not taken");
        within(panel, "window.sound.card()?.name", "\"A tone\"");
        // And where it is comes with it, from the webview itself.
        within(panel, "window.sound.among()?.next", "\"B tone.wav\"");
    });
}
