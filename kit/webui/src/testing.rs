//! For tests that open a panel the way a host would: a hidden host
//! window on this thread, and a message pump to keep the webview going.

use crate::Hwnd;
use std::ffi::c_void;
use std::time::{Duration, Instant};

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w: usize,
    l: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}

windows_link::link!("user32.dll" "system" fn CreateWindowExW(
    ex_style: u32, class: *const u16, title: *const u16, style: u32,
    x: i32, y: i32, w: i32, h: i32,
    parent: Hwnd, menu: *mut c_void, instance: *mut c_void, param: *const c_void
) -> Hwnd);
windows_link::link!("user32.dll" "system" fn DestroyWindow(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32);
windows_link::link!("user32.dll" "system" fn TranslateMessage(msg: *const Msg) -> i32);
windows_link::link!("user32.dll" "system" fn DispatchMessageW(msg: *const Msg) -> isize);
windows_link::link!("ole32.dll" "system" fn OleInitialize(reserved: *mut c_void) -> i32);

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const PM_REMOVE: u32 = 1;

/// A hidden top-level window, as a host's plugin window would be.
pub struct HostWindow(Hwnd);

impl HostWindow {
    pub fn open() -> Self {
        unsafe { OleInitialize(std::ptr::null_mut()) };
        let (class, title): (Vec<u16>, Vec<u16>) = (
            "STATIC".encode_utf16().chain([0]).collect(),
            "host".encode_utf16().chain([0]).collect(),
        );
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                800,
                600,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null(), "host window");
        Self(hwnd)
    }

    pub fn hwnd(&self) -> Hwnd {
        self.0
    }
}

impl Drop for HostWindow {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

/// Runs this thread's messages for `ms`.
pub fn pump(ms: u64) {
    let until = Instant::now() + Duration::from_millis(ms);
    let mut msg: Msg = unsafe { std::mem::zeroed() };
    while Instant::now() < until {
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

// ---- A file let go of over a window, as Explorer would

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

windows_link::link!("ole32.dll" "system" fn DoDragDrop(
    data: *mut c_void, source: *mut c_void, allowed: u32, effect: *mut u32
) -> i32);
windows_link::link!("user32.dll" "system" fn GetCursorPos(at: *mut Point) -> i32);
windows_link::link!("user32.dll" "system" fn WindowFromPoint(at: Point) -> Hwnd);
windows_link::link!("user32.dll" "system" fn GetAncestor(hwnd: Hwnd, which: u32) -> Hwnd);
windows_link::link!("user32.dll" "system" fn GetLastInputInfo(last: *mut LastInput) -> i32);
windows_link::link!("kernel32.dll" "system" fn GetTickCount() -> u32);
windows_link::link!("user32.dll" "system" fn GetGUIThreadInfo(thread: u32, info: *mut GuiThread) -> i32);
windows_link::link!("user32.dll" "system" fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32);
windows_link::link!("kernel32.dll" "system" fn GetCurrentThreadId() -> u32);
windows_link::link!("user32.dll" "system" fn SetWindowPos(
    hwnd: Hwnd, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32
) -> i32);

#[repr(C)]
struct LastInput {
    size: u32,
    at: u32,
}

// What a thread's windows are about: the drag's own window is the one
// that has the pointer captured.
#[repr(C)]
struct GuiThread {
    size: u32,
    flags: u32,
    active: Hwnd,
    focus: Hwnd,
    capture: Hwnd,
    menu: Hwnd,
    moving: Hwnd,
    caret: Hwnd,
    caret_at: [i32; 4],
}

const TOPMOST: isize = -1;
const WM_MOUSEMOVE: u32 = 0x0200;
const SWP_NOACTIVATE_SHOWWINDOW: u32 = 0x0010 | 0x0040;
const COPY: u32 = 1;
const S_DROP: i32 = 0x0004_0100;
const S_CANCEL: i32 = 0x0004_0101;
const ROOT: u32 = 2;
/// How long nobody must have touched the computer for.
const ALONE: Duration = Duration::from_secs(120);
const S_USE_DEFAULT_CURSORS: i32 = 0x0004_0102;
// How many times it is asked whether to go on before it is let go: a
// target is told of what is over it first, and has to answer.
const HOVERS: u32 = 30;

// A drop source that lets go by itself. It is on the stack of
// `drop_file` for as long as anything holds it, so nothing is counted.
#[repr(C)]
struct LetsGo {
    vtbl: *const [usize; 5],
    asked: u32,
    on: Hwnd,
}

// Whether what is under the pointer is `window` or in it. A person can
// move the pointer off it at any moment, and what is dropped on a
// folder is copied there.
fn is_under_pointer(window: Hwnd) -> bool {
    let mut at = Point { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut at) != 0 && GetAncestor(WindowFromPoint(at), ROOT) == window }
}

// How long it is since anybody touched this computer.
fn untouched() -> Duration {
    let mut last = LastInput { size: 8, at: 0 };
    let now = unsafe {
        GetLastInputInfo(&mut last);
        GetTickCount()
    };
    Duration::from_millis(u64::from(now.wrapping_sub(last.at)))
}

unsafe extern "system" fn itself(
    this: *mut c_void,
    _iid: *const c_void,
    out: *mut *mut c_void,
) -> i32 {
    unsafe { *out = this };
    0
}

unsafe extern "system" fn uncounted(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn goes_on(this: *mut LetsGo, _esc: i32, _keys: u32) -> i32 {
    unsafe {
        (*this).asked += 1;
        if !is_under_pointer((*this).on) {
            return S_CANCEL;
        }
        if (*this).asked > HOVERS { S_DROP } else { 0 }
    }
}

unsafe extern "system" fn feedback(_this: *mut c_void, _effect: u32) -> i32 {
    S_USE_DEFAULT_CURSORS
}

/// Shows `window` under the pointer, wherever that is, and drops
/// `file` on it by the system's own drag. The pointer is not moved.
/// Whether the window took it. It is let go of over `window` or not at
/// all, and not begun while anybody is at the computer.
pub fn drop_file(window: &HostWindow, file: &std::path::Path) -> bool {
    assert!(untouched() > ALONE, "somebody is at the computer");
    let mut at = Point { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut at);
        let (x, y) = (at.x - 200, at.y - 150);
        SetWindowPos(window.0, TOPMOST, x, y, 800, 600, SWP_NOACTIVATE_SHOWWINDOW);
    }
    pump(1500);
    let data = crate::drag::DataObject::of(file).expect("a file to drop");
    let vtbl = [
        itself as *const () as usize,
        uncounted as *const () as usize,
        uncounted as *const () as usize,
        goes_on as *const () as usize,
        feedback as *const () as usize,
    ];
    let mut source = LetsGo {
        vtbl: &vtbl,
        asked: 0,
        on: window.0,
    };
    // The drag asks again at each word of the pointer, so it is told
    // over and over that the pointer has moved, to where it is.
    let done = std::sync::atomic::AtomicBool::new(false);
    let mut effect = 0;
    let mine = unsafe { GetCurrentThreadId() };
    let hr = std::thread::scope(|threads| {
        threads.spawn(|| {
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                unsafe {
                    let mut about: GuiThread = std::mem::zeroed();
                    about.size = size_of::<GuiThread>() as u32;
                    if GetGUIThreadInfo(mine, &mut about) != 0 && !about.capture.is_null() {
                        PostMessageW(about.capture, WM_MOUSEMOVE, 1, 0);
                    }
                }
                std::thread::sleep(Duration::from_millis(30));
            }
        });
        let source = (&raw mut source).cast();
        let hr = unsafe { DoDragDrop(data.raw(), source, COPY, &mut effect) };
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        hr
    });
    hr == S_DROP && effect != 0
}
