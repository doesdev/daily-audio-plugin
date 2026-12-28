//! The editor: the page embedded in the host's window (win32 only, not
//! floating). Edits become gestures the host hears at the next flush;
//! every tick it shows what the host and the audio thread did.

use crate::instance::Core;
use clap_sys::ext::gui::*;
use clap_sys::plugin::clap_plugin;
use kit::{BEGIN, END, SET};
use kit_webui::sizes::Size;
use kit_webui::{Action, OnAction, Panel, Values};
use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::rc::Rc;

/// The editor, from when the host asks for one until it lets it go.
///
/// What a window does runs messages, and from one of them the host may
/// ask for something else of the editor, or close it. So nothing here is
/// borrowed while a panel is opened, sized or let go of: a second borrow
/// is a panic, which out of a call of the host's ends the host.
pub struct Gui {
    panel: Option<Rc<Panel>>,
    size: Size,
    // Which of the editors asked for this is, for one that is closed,
    // and maybe asked for again, while it opens.
    which: Rc<()>,
}

impl Gui {
    /// Runs `js` in the open page, for tests.
    #[cfg(test)]
    pub fn eval(&self, js: &str, done: impl Fn(String) + Send + 'static) -> bool {
        self.panel
            .as_ref()
            .is_some_and(|panel| panel.eval(js, done))
    }
}

fn win32(api: *const c_char, floating: bool) -> bool {
    !floating && !api.is_null() && unsafe { CStr::from_ptr(api) } == CLAP_WINDOW_API_WIN32
}

// Gestures for the host, which hears them at its next flush.
fn gestures(core: *const Core) -> OnAction {
    Rc::new(move |action| {
        let Some(core) = (unsafe { core.as_ref() }) else {
            return;
        };

        let shared = &core.shared;
        match action {
            Action::Begin(index) => shared.edit(index, BEGIN),
            Action::Set(index, value) => {
                shared.set(index, value);
                shared.edit(index, SET);
            }
            Action::End(index) => shared.edit(index, END),
            Action::Ready | Action::Blur => return,
        }
        core.request_flush();
    })
}

unsafe extern "C" fn is_api_supported(
    _: *const clap_plugin,
    api: *const c_char,
    floating: bool,
) -> bool {
    win32(api, floating)
}

unsafe extern "C" fn get_preferred_api(
    _: *const clap_plugin,
    api: *mut *const c_char,
    floating: *mut bool,
) -> bool {
    let (Some(api), Some(floating)) = (unsafe { api.as_mut() }, unsafe { floating.as_mut() })
    else {
        return false;
    };

    *api = CLAP_WINDOW_API_WIN32.as_ptr();
    *floating = false;
    true
}

unsafe extern "C" fn create(
    plugin: *const clap_plugin,
    api: *const c_char,
    floating: bool,
) -> bool {
    let Some(core) = (unsafe { Core::from(plugin) }) else {
        return false;
    };
    if !win32(api, floating) {
        return false;
    }

    let gui = Gui {
        panel: None,
        size: Size::open(core.spec.info),
        which: Rc::new(()),
    };
    let was = core.gui.borrow_mut().replace(gui);
    drop(was);
    true
}

/// Lets the editor go, if there is one.
pub fn close(core: &Core) {
    let gui = core.gui.borrow_mut().take();
    drop(gui);
}

unsafe extern "C" fn destroy(plugin: *const clap_plugin) {
    if let Some(core) = unsafe { Core::from(plugin) } {
        close(core);
    }
}

unsafe extern "C" fn set_scale(plugin: *const clap_plugin, scale: f64) -> bool {
    let Some(core) = (unsafe { Core::from(plugin) }) else {
        return false;
    };
    if !(scale.is_finite() && scale > 0.0) {
        return false;
    }

    let mut gui = core.gui.borrow_mut();
    let Some(gui) = gui.as_mut() else {
        return false;
    };
    gui.size.scaled(scale);
    true
}

unsafe extern "C" fn get_size(
    plugin: *const clap_plugin,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    let (Some(core), Some(width), Some(height)) = (
        unsafe { Core::from(plugin) },
        unsafe { width.as_mut() },
        unsafe { height.as_mut() },
    ) else {
        return false;
    };
    let gui = core.gui.borrow();
    let Some(gui) = gui.as_ref() else {
        return false;
    };

    (*width, *height) = gui.size.now();
    true
}

unsafe extern "C" fn can_resize(_: *const clap_plugin) -> bool {
    true
}

unsafe extern "C" fn get_resize_hints(
    _: *const clap_plugin,
    hints: *mut clap_gui_resize_hints,
) -> bool {
    let Some(hints) = (unsafe { hints.as_mut() }) else {
        return false;
    };

    *hints = clap_gui_resize_hints {
        can_resize_horizontally: true,
        can_resize_vertically: true,
        preserve_aspect_ratio: false,
        aspect_ratio_width: 0,
        aspect_ratio_height: 0,
    };
    true
}

unsafe extern "C" fn adjust_size(
    plugin: *const clap_plugin,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    let (Some(core), Some(width), Some(height)) = (
        unsafe { Core::from(plugin) },
        unsafe { width.as_mut() },
        unsafe { height.as_mut() },
    ) else {
        return false;
    };

    let gui = core.gui.borrow();
    let least = gui.as_ref().map(|gui| gui.size.least());
    let (min_w, min_h) = least.unwrap_or(core.spec.info.min_size);
    *width = (*width).max(min_w);
    *height = (*height).max(min_h);
    true
}

unsafe extern "C" fn set_size(plugin: *const clap_plugin, width: u32, height: u32) -> bool {
    let Some(core) = (unsafe { Core::from(plugin) }) else {
        return false;
    };
    let mut open = core.gui.borrow_mut();
    let Some(gui) = open.as_mut() else {
        return false;
    };

    let keep = gui.size.resized((width, height));
    let panel = gui.panel.clone();
    drop(open);
    if let Some(panel) = panel {
        panel.resize((width, height), keep);
    }
    true
}

unsafe extern "C" fn set_parent(plugin: *const clap_plugin, window: *const clap_window) -> bool {
    let (Some(core), Some(window)) = (unsafe { Core::from(plugin) }, unsafe { window.as_ref() })
    else {
        return false;
    };
    if !win32(window.api, false) {
        return false;
    }

    let parent = unsafe { window.specific.win32 };
    let opens = core.gui.borrow_mut().as_mut().map(|gui| {
        gui.size.shown();
        (gui.which.clone(), gui.size.now())
    });
    let Some((which, (width, height))) = opens else {
        return false;
    };

    // Settings, then meters, kept current from what every thread shares.
    let count = core.spec.params.len();
    let values: Values = (0..core.spec.total())
        .map(|i| Cell::new(core.shared.value(i).unwrap_or(0.0)))
        .collect::<Vec<_>>()
        .into();
    let shown = values.clone();
    let shared = core.shared.clone();
    let levels = kit::Levels::new(&core.spec);
    let pull = Box::new(move || {
        let scope = shared.scope();
        for (i, cell) in shown.iter().enumerate() {
            let now = match i < count {
                true => shared.value(i).unwrap_or(0.0),
                false => shared.meter(i - count),
            };
            cell.set(levels.read(i, now, Some(&scope)));
        }
    });
    let Some(panel) = Panel::open(
        core.spec,
        core.adopt,
        parent,
        (width as i32, height as i32),
        values,
        gestures(core),
        pull,
    ) else {
        return false;
    };
    let panel = Rc::new(panel);
    // The sound itself: here the editor and the audio thread share it.
    let scope = std::rc::Rc::new(std::cell::RefCell::new(Some(core.shared.scope())));
    panel.feed(kit_webui::feed::live(core.spec, scope.clone()));
    panel.side(scope.clone());
    panel.hear(kit_webui::feed::learner(core.spec, scope));
    panel.host_menu(Box::new(crate::menu::Menu::of(core)));

    // It may have been closed while it opened, or given another size.
    let mut open = core.gui.borrow_mut();
    let Some(gui) = open.as_mut().filter(|gui| Rc::ptr_eq(&gui.which, &which)) else {
        drop(open);
        return false;
    };
    let was = gui.panel.replace(panel.clone());
    let now = gui.size.now();
    drop(open);
    drop(was);
    if now != (width, height) {
        panel.resize(now, None);
    }
    true
}

unsafe extern "C" fn set_transient(_: *const clap_plugin, _: *const clap_window) -> bool {
    false
}

unsafe extern "C" fn suggest_title(_: *const clap_plugin, _: *const c_char) {}

unsafe extern "C" fn show(_: *const clap_plugin) -> bool {
    true
}

unsafe extern "C" fn hide(_: *const clap_plugin) -> bool {
    true
}

static GUI: clap_plugin_gui = clap_plugin_gui {
    is_api_supported: Some(is_api_supported),
    get_preferred_api: Some(get_preferred_api),
    create: Some(create),
    destroy: Some(destroy),
    set_scale: Some(set_scale),
    get_size: Some(get_size),
    can_resize: Some(can_resize),
    get_resize_hints: Some(get_resize_hints),
    adjust_size: Some(adjust_size),
    set_size: Some(set_size),
    set_parent: Some(set_parent),
    set_transient: Some(set_transient),
    suggest_title: Some(suggest_title),
    show: Some(show),
    hide: Some(hide),
};

pub fn extension(id: &CStr) -> Option<*const c_void> {
    (id == CLAP_EXT_GUI).then_some(&GUI as *const _ as *const c_void)
}

// The editor as a host would open it, in a hidden window, with no host
// callbacks: a drag in the page must become a gesture for the host.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Descriptor;
    use crate::testing::no_host;
    use kit::{Asset, Block, Info, Param, Plugin, Role, range};
    use kit_webui::Knock;
    use kit_webui::testing::{HostWindow, WayOut, pump};
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    const GAIN: u32 = 10;

    struct Gain;

    impl Plugin for Gain {
        const INFO: &'static Info = &Info {
            name: "Editor test",
            vendor: "kit",
            url: "",
            description: "",
            version: "0.0.0",
            clap_id: "dev.kit.editor-test",
            vst3_processor: [1, 2, 3, 4],
            vst3_controller: [5, 6, 7, 8],
            role: Role::Effect,
            audio_in: 2,
            audio_out: 2,
            midi_in: false,
            midi_out: false,
            size: (480, 300),
            min_size: (320, 200),
        };
        const PARAMS: &'static [Param] =
            &[range(GAIN, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "")];
        const ASSETS: &'static [Asset] = &[(
            "/main.js",
            "text/javascript",
            "import { mount, auto } from './kit/kit.js'\nmount(auto)\n",
        )];

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, _block: &mut Block) {}
    }

    fn eval(core: &Core, js: &str) -> Option<String> {
        let out = Arc::new(Mutex::new(None));
        let slot = out.clone();
        let sent = core
            .gui
            .borrow()
            .as_ref()?
            .eval(js, move |r| *slot.lock().unwrap() = Some(r));
        if !sent {
            return None;
        }

        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            pump(10);
            if let Some(r) = out.lock().unwrap().take() {
                return Some(r);
            }
        }
        None
    }

    #[test]
    #[ignore = "opens a WebView2; npm run check runs it on Windows"]
    fn a_drag_in_the_editor_becomes_a_host_gesture() {
        let window_host = HostWindow::open();
        let desc = Descriptor::of::<Gain>();
        let host = no_host();
        let plugin = crate::create::<Gain>(desc.raw(), &host);
        let core = unsafe { Core::from(plugin) }.expect("plugin");
        let window = clap_window {
            api: CLAP_WINDOW_API_WIN32.as_ptr(),
            specific: clap_window_handle {
                win32: window_host.hwnd(),
            },
        };

        assert!(unsafe { create(plugin, CLAP_WINDOW_API_WIN32.as_ptr(), false) });
        assert!(
            !unsafe { create(plugin, c"cocoa".as_ptr(), false) },
            "win32 only"
        );
        assert!(unsafe { set_parent(plugin, &window) });

        let ready = "document.getElementById('app').dataset.ready";
        let until = Instant::now() + Duration::from_secs(20);
        while eval(core, ready).as_deref() != Some("\"true\"") {
            assert!(Instant::now() < until, "the page loads");
        }

        let gesture = format!(
            "for (const m of [{{type:'begin',id:{GAIN}}},{{type:'set',id:{GAIN},value:0.3}},{{type:'end',id:{GAIN}}}]) window.ipc.postMessage(JSON.stringify(m))"
        );
        eval(core, &gesture).expect("gesture");
        pump(100);
        assert_eq!(core.shared.value(0), Some(0.3));
        assert_eq!(
            core.shared.take_edit(0),
            kit::BEGIN | kit::SET | kit::END,
            "the whole gesture waits for the host's next flush"
        );

        // The editor first, then the plugin itself.
        unsafe {
            destroy(plugin);
            let free = (*plugin).destroy.expect("destroy");
            free(plugin);
        }
    }

    // An editor takes a while to open, and the window's messages are run
    // while it does: a host may ask about the editor, or close it, from
    // one of them.
    #[test]
    #[ignore = "opens a WebView2; npm run check runs it on Windows"]
    fn a_host_may_ask_and_close_while_the_editor_is_still_opening() {
        for closes in [false, true] {
            let window_host = HostWindow::open();
            let desc = Descriptor::of::<Gain>();
            let host = no_host();
            let plugin = crate::create::<Gain>(desc.raw(), &host);
            let window = clap_window {
                api: CLAP_WINDOW_API_WIN32.as_ptr(),
                specific: clap_window_handle {
                    win32: window_host.hwnd(),
                },
            };
            assert!(unsafe { create(plugin, CLAP_WINDOW_API_WIN32.as_ptr(), false) });

            let asked = Rc::new(Cell::new(0));
            let count = asked.clone();
            let knock = Knock::new(move || unsafe {
                let (mut w, mut h) = (0, 0);
                get_size(plugin, &mut w, &mut h);
                adjust_size(plugin, &mut w, &mut h);
                set_size(plugin, 500, 320);
                set_scale(plugin, 1.0);
                if closes {
                    destroy(plugin);
                }
                count.set(count.get() + 1);
            })
            .expect("a window");
            knock.knocker().knock();
            let shown = unsafe { set_parent(plugin, &window) };
            assert_eq!(asked.get(), 1, "it was asked as it opened");
            assert_eq!(shown, !closes, "one that was closed is not open");
            pump(100);
            unsafe {
                destroy(plugin);
                (*plugin).destroy.expect("destroy")(plugin);
            }
        }
    }

    #[test]
    #[ignore = "opens a WebView2; npm run check runs it on Windows"]
    fn a_window_that_goes_while_the_editor_is_still_opening_does_not_hold_its_host() {
        // How long after it is asked for, in ms: a webview is made in
        // steps, each with a wait of its own.
        let moments = (0..400).step_by(25);
        for (closes, after) in moments.flat_map(|ms| [(false, ms), (true, ms)]) {
            let there = Rc::new(RefCell::new(Some(HostWindow::open())));
            let desc = Descriptor::of::<Gain>();
            let host = no_host();
            let plugin = crate::create::<Gain>(desc.raw(), &host);
            let window = clap_window {
                api: CLAP_WINDOW_API_WIN32.as_ptr(),
                specific: clap_window_handle {
                    win32: there.borrow().as_ref().unwrap().hwnd(),
                },
            };
            assert!(unsafe { create(plugin, CLAP_WINDOW_API_WIN32.as_ptr(), false) });

            let goes = there.clone();
            let knock = Knock::new(move || {
                if closes {
                    unsafe { destroy(plugin) };
                }
                drop(goes.borrow_mut().take());
            })
            .expect("a window");
            let knocker = knock.knocker();
            let later = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(after));
                knocker.knock();
            });
            let since = Instant::now();
            let way_out = WayOut::after(Duration::from_secs(10));
            let shown = unsafe { set_parent(plugin, &window) };
            let took = since.elapsed();
            drop(way_out);
            let case = format!("gone after {after} ms, closed first: {closes}");
            assert!(took < Duration::from_secs(9), "{case}: it waits for good");
            assert_eq!(shown, there.borrow().is_some(), "{case}");
            later.join().unwrap();
            pump(20);
            unsafe {
                destroy(plugin);
                (*plugin).destroy.expect("destroy")(plugin);
            }
        }
    }

    // A plugin whose side asks the window for whatever its page says,
    // and says back what came of it.
    struct Asking;

    struct Desk;

    impl kit::Side for Desk {
        fn hear(&mut self, message: &str, hand: &kit::Hand) {
            hand.ask(match message {
                "\"keyboard\"" => kit::Ask::Keyboard,
                "\"drag\"" => kit::Ask::Drag("nowhere/take 1.mid".into()),
                _ => kit::Ask::Show("nowhere/take 2.mid".into()),
            });
        }

        fn answered(&mut self, _: &kit::Ask, went: Result<(), String>, hand: &kit::Hand) {
            hand.say(&format!("{:?}", went.err().unwrap_or("done".into())));
        }
    }

    impl Plugin for Asking {
        const INFO: &'static Info = &Info {
            name: "Asking test",
            clap_id: "dev.kit.asking-test",
            vst3_processor: [1, 2, 3, 5],
            vst3_controller: [5, 6, 7, 9],
            ..*Gain::INFO
        };
        const PARAMS: &'static [Param] = Gain::PARAMS;
        const ASSETS: &'static [Asset] = &[(
            "/main.js",
            "text/javascript",
            "import { attach } from './kit/kit.js'\n\
             const { tellSide, onSide } = attach()\n\
             window.heard = []\n\
             onSide((said) => window.heard.push(said))\n\
             window.tell = tellSide\n\
             document.getElementById('app').dataset.ready = 'true'\n",
        )];

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, _block: &mut Block) {}

        fn side() -> Option<Box<dyn kit::Side>> {
            Some(Box::new(Desk))
        }
    }

    #[test]
    #[ignore = "opens a WebView2; npm run check runs it on Windows"]
    fn an_editor_takes_the_whole_screen_and_goes_back_to_the_size_its_host_gives() {
        let window_host = HostWindow::open();
        let desc = Descriptor::of::<Gain>();
        let host = no_host();
        let plugin = crate::create::<Gain>(desc.raw(), &host);
        let core = unsafe { Core::from(plugin) }.expect("plugin");
        let window = clap_window {
            api: CLAP_WINDOW_API_WIN32.as_ptr(),
            specific: clap_window_handle {
                win32: window_host.hwnd(),
            },
        };
        assert!(unsafe { create(plugin, CLAP_WINDOW_API_WIN32.as_ptr(), false) });
        assert!(unsafe { set_parent(plugin, &window) });
        let until_is = |js: &str, want: &str| {
            let until = Instant::now() + Duration::from_secs(20);
            loop {
                let got = eval(core, js);
                if got.as_deref() == Some(want) {
                    return;
                }
                assert!(Instant::now() < until, "{js}: {got:?}, not {want}");
            }
        };
        let press = |key: &str| {
            let js =
                format!("window.dispatchEvent(new KeyboardEvent('keydown', {{ key: '{key}' }}))");
            eval(core, &js).expect("a key");
        };
        // The page is told it can, and says so with its button.
        until_is("window.kit.store.get().full", "false");
        press("F11");
        until_is("window.kit.store.get().full", "true");
        until_is("innerWidth * devicePixelRatio > 600", "true");
        // The host may size it meanwhile: that is for later.
        assert!(unsafe { set_size(plugin, 480, 300) });
        pump(100);
        until_is("innerWidth * devicePixelRatio > 600", "true");

        press("Escape");
        until_is("window.kit.store.get().full", "false");
        let size = "[innerWidth, innerHeight].map((n) => Math.round(n * devicePixelRatio)).join()";
        until_is(size, "\"480,300\"");

        // Shut while it has the screen, it takes its window with it.
        press("F11");
        until_is("window.kit.store.get().full", "true");
        unsafe {
            destroy(plugin);
            let free = (*plugin).destroy.expect("destroy");
            free(plugin);
        }
    }

    #[test]
    #[ignore = "opens a WebView2; npm run check runs it on Windows"]
    fn what_a_side_asks_of_its_window_is_done_and_its_page_told() {
        let window_host = HostWindow::open();
        let desc = Descriptor::of::<Asking>();
        let host = no_host();
        let plugin = crate::create::<Asking>(desc.raw(), &host);
        let core = unsafe { Core::from(plugin) }.expect("plugin");
        let window = clap_window {
            api: CLAP_WINDOW_API_WIN32.as_ptr(),
            specific: clap_window_handle {
                win32: window_host.hwnd(),
            },
        };
        assert!(unsafe { create(plugin, CLAP_WINDOW_API_WIN32.as_ptr(), false) });
        assert!(unsafe { set_parent(plugin, &window) });
        let within = |js: &str, want: &str| {
            let until = Instant::now() + Duration::from_secs(20);
            loop {
                let got = eval(core, js);
                if got.as_deref() == Some(want) {
                    return;
                }
                assert!(Instant::now() < until, "{js}: {got:?}, not {want}");
            }
        };
        within("document.getElementById('app').dataset.ready", "\"true\"");

        // From the page's word, through the side, to the window and
        // back: a file that is not there is said so, in words.
        let cases = [
            ("keyboard", "done"),
            ("drag", "take 1.mid is not there any more"),
            ("show", "take 2.mid is not there any more"),
        ];
        for (word, said) in cases {
            eval(
                core,
                &format!("window.heard.length = 0; window.tell('{word}')"),
            );
            within("window.heard.join()", &format!("{said:?}"));
        }

        unsafe {
            destroy(plugin);
            let free = (*plugin).destroy.expect("destroy");
            free(plugin);
        }
    }
}
