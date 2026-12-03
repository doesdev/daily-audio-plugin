//! The setup's window: the page in `setup/ui`, in the system webview,
//! in a window of its own. A thin shell: everything the page says is
//! handed to `session::hear`, and the page is told what comes back.
//! Windows only. After the kit's editor window (`kit/webui`), which
//! is the same thing as a child of a host's window.

use crate::install::Layout;
use crate::pack::Pack;
use crate::session::{self, Machine, Reply};
use crate::windows;
use std::borrow::Cow;
use std::cell::RefCell;
use std::ffi::c_void;
use std::num::NonZeroIsize;
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::http::{Response, StatusCode, header};
use wry::raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

type Hwnd = *mut c_void;
type Wndproc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClassW {
    style: u32,
    wndproc: Option<Wndproc>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: *mut c_void,
    icon: *mut c_void,
    cursor: *mut c_void,
    background: *mut c_void,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}

#[repr(C)]
#[derive(Default)]
struct RectL {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

windows_link::link!("user32.dll" "system" fn RegisterClassW(class: *const WndClassW) -> u16);
windows_link::link!("user32.dll" "system" fn CreateWindowExW(
    ex_style: u32, class: *const u16, title: *const u16, style: u32,
    x: i32, y: i32, w: i32, h: i32,
    parent: Hwnd, menu: *mut c_void, instance: *mut c_void, param: *const c_void
) -> Hwnd);
windows_link::link!("user32.dll" "system" fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize);
windows_link::link!("user32.dll" "system" fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32);
windows_link::link!("user32.dll" "system" fn TranslateMessage(msg: *const Msg) -> i32);
windows_link::link!("user32.dll" "system" fn DispatchMessageW(msg: *const Msg) -> isize);
windows_link::link!("user32.dll" "system" fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32);
windows_link::link!("user32.dll" "system" fn PostQuitMessage(code: i32));
windows_link::link!("user32.dll" "system" fn DestroyWindow(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn GetClientRect(hwnd: Hwnd, rect: *mut RectL) -> i32);
windows_link::link!("user32.dll" "system" fn GetSystemMetrics(index: i32) -> i32);
windows_link::link!("user32.dll" "system" fn GetDpiForSystem() -> u32);
windows_link::link!("user32.dll" "system" fn SetProcessDpiAwarenessContext(context: isize) -> i32);
windows_link::link!("user32.dll" "system" fn LoadCursorW(instance: *mut c_void, name: *const u16) -> *mut c_void);
windows_link::link!("user32.dll" "system" fn SetTimer(hwnd: Hwnd, id: usize, ms: u32, func: *const c_void) -> usize);
windows_link::link!("user32.dll" "system" fn MessageBoxW(hwnd: Hwnd, text: *const u16, title: *const u16, kind: u32) -> i32);
windows_link::link!("kernel32.dll" "system" fn GetModuleHandleW(name: *const u16) -> *mut c_void);

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_SETFOCUS: u32 = 0x0007;
const WM_CLOSE: u32 = 0x0010;
const WM_TIMER: u32 = 0x0113;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
// The arrow: without a cursor of its own a window shows the busy one.
const IDC_ARROW: *const u16 = 32512 as *const u16;
const PER_MONITOR_AWARE_V2: isize = -4;
const MB_ICONWARNING: u32 = 0x30;

const TITLE: &str = "Daily Audio Plugin Setup";
const SCHEME: &str = "dap";
const START: &str = "dap://localhost/index.html";
/// The page's size, as the design has it, before the screen's scale.
const SIZE: (i32, i32) = (760, 720);
/// How long a self-test waits for the page before giving up.
const SELF_TEST_MS: u32 = 30_000;

thread_local! {
    // The webview, where the window's own messages can reach it.
    static VIEW: RefCell<Option<WebView>> = const { RefCell::new(None) };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn warn(text: &str) {
    let (text, title) = (wide(text), wide(TITLE));
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONWARNING,
        )
    };
}

fn client(hwnd: Hwnd) -> Rect {
    let mut rect = RectL::default();
    unsafe { GetClientRect(hwnd, &mut rect) };
    Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: PhysicalSize::new(rect.right.max(0) as u32, rect.bottom.max(0) as u32).into(),
    }
}

unsafe extern "system" fn wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_SIZE => {
            // Borrowed only if nobody else has it: a message can
            // arrive while the view is being put in or taken out.
            VIEW.with(|view| {
                if let Ok(Some(view)) = view.try_borrow().as_deref() {
                    let _ = view.set_bounds(client(hwnd));
                }
            });
            0
        }
        WM_SETFOCUS => {
            VIEW.with(|view| {
                if let Ok(Some(view)) = view.try_borrow().as_deref() {
                    let _ = view.focus();
                }
            });
            0
        }
        // The only timer is the self-test's: the page never answered.
        WM_TIMER => {
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

struct Parent(Hwnd);

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let hwnd = NonZeroIsize::new(self.0 as isize).ok_or(HandleError::Unavailable)?;
        let raw = RawWindowHandle::Win32(Win32WindowHandle::new(hwnd));
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

fn serve(path: &str) -> Response<Cow<'static, [u8]>> {
    let found: Option<(&str, &'static str)> = match path {
        "/" | "/index.html" => Some(("text/html", include_str!("../ui/index.html"))),
        "/setup.css" => Some(("text/css", include_str!("../ui/setup.css"))),
        "/setup.js" => Some(("text/javascript", include_str!("../ui/setup.js"))),
        "/fonts.css" => Some(("text/css", include_str!("../../kit/ui/fonts.css"))),
        _ => None,
    };
    let (status, kind, body) = match found {
        Some((kind, body)) => (StatusCode::OK, kind, body),
        None => (StatusCode::NOT_FOUND, "text/plain", "not found"),
    };
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, kind)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Cow::Borrowed(body.as_bytes()))
        .unwrap_or_default()
}

// The machine as the window knows it. A self-test touches nothing
// outside its own folder: no administrator, no Installed apps.
struct Real {
    local: PathBuf,
    layout: Layout,
    made: String,
    testing: bool,
}

impl Machine for Real {
    fn system(&self, on: bool) -> Result<(), String> {
        match self.testing {
            true => Ok(()),
            false => windows::system(&self.local, on),
        }
    }

    fn settle(&self, any_left: bool) {
        if !self.testing {
            windows::settle(&self.layout, &self.made, any_left);
        }
    }
}

fn tell(told: &serde_json::Value) {
    VIEW.with(|view| {
        if let Ok(Some(view)) = view.try_borrow().as_deref() {
            let _ = view.evaluate_script(&format!("window.dap.told({told})"));
        }
    });
}

fn value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == flag)
        .and_then(|at| args.get(at + 1).cloned())
}

/// Opens the window and stays until it is closed.
///
/// `--uninstall` opens it with nothing ticked, which is what Installed
/// apps starts. `--self-test FILE` opens it, waits for the page to
/// draw the list, writes what the page shows to FILE and closes: the
/// check that the window, the webview and the page work together on
/// a real Windows. `--local DIR` is as on the command line.
pub fn main(args: &[String]) -> ExitCode {
    unsafe { SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2) };
    let pack = match Pack::read(crate::CARRIED) {
        Ok(pack) => pack,
        Err(broken) => {
            warn(&broken.0);
            return ExitCode::FAILURE;
        }
    };
    let Some(local) = value(args, "--local")
        .or_else(|| std::env::var("LOCALAPPDATA").ok())
        .map(PathBuf::from)
    else {
        warn("Windows did not say where your account's programs go.");
        return ExitCode::FAILURE;
    };
    let layout = Layout::user(&local);
    let self_test = value(args, "--self-test").map(PathBuf::from);
    let uninstall = args.iter().any(|arg| arg == "--uninstall");
    let machine = Real {
        local,
        layout: layout.clone(),
        made: pack.made.clone(),
        testing: self_test.is_some(),
    };

    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let class_name = wide("dap-setup");
    let class = WndClassW {
        style: 0,
        wndproc: Some(wndproc),
        cls_extra: 0,
        wnd_extra: 0,
        instance,
        icon: std::ptr::null_mut(),
        cursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW) },
        background: std::ptr::null_mut(),
        menu_name: std::ptr::null(),
        class_name: class_name.as_ptr(),
    };
    unsafe { RegisterClassW(&class) };

    // The design's size at this screen's scale, with room for the
    // title bar and frame, in the middle of the screen.
    let scale = unsafe { GetDpiForSystem() }.max(96) as i32;
    let (w, h) = ((SIZE.0 + 16) * scale / 96, (SIZE.1 + 40) * scale / 96);
    let (screen_w, screen_h) =
        unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let title = wide(TITLE);
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN,
            ((screen_w - w) / 2).max(0),
            ((screen_h - h) / 2).max(0),
            w,
            h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        warn("The setup's window could not be opened.");
        return ExitCode::FAILURE;
    }

    let heard = Rc::new((pack, layout.clone(), machine));
    let asked = Rc::clone(&heard);
    let window = hwnd as isize;
    let testing = self_test.clone();
    let mut context = WebContext::new(Some(std::env::temp_dir().join("dap-setup-webview2")));
    let built = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol(SCHEME.into(), |_, req| serve(req.uri().path()))
        .with_url(START)
        .with_bounds(client(hwnd))
        .with_ipc_handler(move |req| {
            let (pack, layout, machine) = &*asked;
            // Installed apps' Uninstall opens with nothing ticked, so
            // the button already says what removing everything is.
            let said = match uninstall && req.body().contains("\"ready\"") {
                true => r#"{"do":"plan","ticked":[]}"#,
                false => req.body().as_str(),
            };
            match session::hear(pack, layout, machine, said) {
                Reply::Tell(told) => {
                    tell(&told);
                    if let Some(file) = &testing {
                        report(file.clone(), window);
                    }
                }
                Reply::Folder => windows::open_folder(&layout.vst3),
                Reply::Close => {
                    unsafe { PostMessageW(window as Hwnd, WM_CLOSE, 0, 0) };
                }
                Reply::Nothing => {}
            }
        })
        .build_as_child(&Parent(hwnd));
    let view = match built {
        Ok(view) => view,
        Err(_) => {
            warn(
                "The setup's window needs Microsoft Edge WebView2, which Windows 11 has. \
                 Without it, run this from a terminal: dap-setup --install",
            );
            return ExitCode::FAILURE;
        }
    };
    VIEW.with(|slot| *slot.borrow_mut() = Some(view));
    if self_test.is_some() {
        unsafe { SetTimer(hwnd, 1, SELF_TEST_MS, std::ptr::null()) };
    }

    let mut msg = unsafe { std::mem::zeroed::<Msg>() };
    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    // Taken out first and dropped after, so nothing the webview does
    // on its way out finds the slot held.
    let view = VIEW.with(|slot| slot.borrow_mut().take());
    drop(view);
    drop(heard);
    // A self-test passed if the page's account of itself was written.
    match self_test {
        Some(file) if !file.exists() => ExitCode::FAILURE,
        _ => ExitCode::SUCCESS,
    }
}

// For the self-test: ask the page what it shows, write that down and
// close the window.
fn report(file: PathBuf, window: isize) {
    let ask = "JSON.stringify({ title: document.title, \
               rows: [...document.querySelectorAll('.row .name')].map((n) => n.textContent), \
               wills: [...document.querySelectorAll('.row .will')].map((n) => n.textContent), \
               button: document.getElementById('go').textContent })";
    VIEW.with(|view| {
        if let Ok(Some(view)) = view.try_borrow().as_deref() {
            let _ = view.evaluate_script_with_callback(ask, move |shown| {
                let _ = std::fs::write(&file, shown);
                unsafe { PostMessageW(window as Hwnd, WM_CLOSE, 0, 0) };
            });
        }
    });
}
