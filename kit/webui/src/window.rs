//! The editor's own child window inside the one the host hands over.
//! It owns the UI timer and its tick callback, so there is no global
//! registry: the window keeps a pointer to its callback and frees it
//! when it is destroyed.

use std::ffi::c_void;
use std::sync::OnceLock;

pub type Hwnd = *mut c_void;
pub(crate) type Wndproc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
pub(crate) struct WndClassW {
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

impl WndClassW {
    /// A class of this library's with nothing to it but what it does.
    pub(crate) fn plain(wndproc: Wndproc, name: &'static [u16]) -> Self {
        Self {
            style: 0,
            wndproc: Some(wndproc),
            cls_extra: 0,
            wnd_extra: 0,
            instance: module(),
            icon: std::ptr::null_mut(),
            cursor: std::ptr::null_mut(),
            background: std::ptr::null_mut(),
            menu_name: std::ptr::null(),
            class_name: name.as_ptr(),
        }
    }

    /// The pointer shown over it, for one with nothing of its own.
    pub(crate) fn points_with(&mut self, cursor: *mut c_void) {
        self.cursor = cursor;
    }
}

windows_link::link!("user32.dll" "system" fn RegisterClassW(class: *const WndClassW) -> u16);
windows_link::link!("user32.dll" "system" fn UnregisterClassW(name: *const u16, instance: *mut c_void) -> i32);
windows_link::link!("user32.dll" "system" fn CreateWindowExW(
    ex_style: u32, class: *const u16, title: *const u16, style: u32,
    x: i32, y: i32, w: i32, h: i32,
    parent: Hwnd, menu: *mut c_void, instance: *mut c_void, param: *const c_void
) -> Hwnd);
windows_link::link!("user32.dll" "system" fn DestroyWindow(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize);
windows_link::link!("user32.dll" "system" fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize);
windows_link::link!("user32.dll" "system" fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize);
windows_link::link!("user32.dll" "system" fn SetTimer(hwnd: Hwnd, id: usize, ms: u32, func: *const c_void) -> usize);
windows_link::link!("user32.dll" "system" fn KillTimer(hwnd: Hwnd, id: usize) -> i32);
windows_link::link!("user32.dll" "system" fn SetWindowPos(
    hwnd: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, h: i32, flags: u32
) -> i32);
windows_link::link!("user32.dll" "system" fn SetFocus(hwnd: Hwnd) -> Hwnd);
windows_link::link!("user32.dll" "system" fn SetParent(hwnd: Hwnd, parent: Hwnd) -> Hwnd);
windows_link::link!("user32.dll" "system" fn GetAncestor(hwnd: Hwnd, which: u32) -> Hwnd);
windows_link::link!("user32.dll" "system" fn IsWindowVisible(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn IsWindow(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn MonitorFromWindow(hwnd: Hwnd, or: u32) -> *mut c_void);
windows_link::link!("kernel32.dll" "system" fn GetModuleHandleExW(
    flags: u32, name: *const u16, module: *mut *mut c_void
) -> i32);

windows_link::link!("user32.dll" "system" fn GetCursorPos(at: *mut Point) -> i32);
windows_link::link!("user32.dll" "system" fn MonitorFromPoint(at: Point, or: u32) -> *mut c_void);
windows_link::link!("user32.dll" "system" fn GetMonitorInfoW(monitor: *mut c_void, info: *mut MonitorInfo) -> i32);

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default)]
struct MonitorInfo {
    size: u32,
    whole: [i32; 4],
    work: [i32; 4],
    flags: u32,
}

const NEAREST: u32 = 2;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WS_POPUP: u32 = 0x8000_0000;
const GA_ROOT: u32 = 2;
const GWL_STYLE: i32 = -16;
const GWLP_HWNDPARENT: i32 = -8;
const GWLP_USERDATA: i32 = -21;
const WM_TIMER: u32 = 0x0113;
const WM_CLOSE: u32 = 0x0010;
const WM_NCDESTROY: u32 = 0x0082;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_FRAMECHANGED: u32 = 0x0020;
const FROM_ADDRESS: u32 = 0x4;
const UNCHANGED_REFCOUNT: u32 = 0x2;
const TIMER_ID: usize = 1;

type Tick = Box<dyn Fn()>;

// What a window of ours does: on its timer, and when it is asked to
// shut, which only one on a screen of its own can be.
struct Does {
    tick: Tick,
    shut: Tick,
}

pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn class_name() -> &'static [u16] {
    static NAME: OnceLock<Vec<u16>> = OnceLock::new();
    NAME.get_or_init(|| wide("kit-editor"))
}

// This DLL's module handle: classes must belong to it, not the host.
pub(crate) fn module() -> *mut c_void {
    let anchor = module as fn() -> *mut c_void as *const u16;
    let mut handle = std::ptr::null_mut();
    unsafe { GetModuleHandleExW(FROM_ADDRESS | UNCHANGED_REFCOUNT, anchor, &mut handle) };
    handle
}

unsafe extern "system" fn wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    let does = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut Does;

    match msg {
        WM_TIMER if !does.is_null() => {
            unsafe { ((*does).tick)() };
            0
        }
        // The window is the host's to shut and not a key's.
        WM_CLOSE if !does.is_null() => {
            unsafe { ((*does).shut)() };
            0
        }
        WM_NCDESTROY => {
            if !does.is_null() {
                unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
                drop(unsafe { Box::from_raw(does) });
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

/// Registers the window class. A second register fails harmlessly with
/// "already exists", and is needed where one that was done with the
/// library, and took the class with it, has opened it again.
fn register() {
    let class = WndClassW::plain(wndproc, class_name());
    unsafe { RegisterClassW(&class) };
}

/// Classes a DLL registers outlive it unless removed; call on unload.
pub fn unregister() {
    unsafe { UnregisterClassW(class_name().as_ptr(), module()) };
    crate::knock::unregister();
    crate::apart::unregister();
}

/// A child window of `parent` that calls `tick` every `ms`, and `shut`
/// when it is asked to shut while it covers a screen (`cover`).
pub fn create(
    parent: Hwnd,
    width: i32,
    height: i32,
    ms: u32,
    tick: Tick,
    shut: Tick,
) -> Option<Hwnd> {
    register();
    let style = WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN;
    let title = wide("");
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name().as_ptr(),
            title.as_ptr(),
            style,
            0,
            0,
            width,
            height,
            parent,
            std::ptr::null_mut(),
            module(),
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        return None;
    }

    let does = Box::into_raw(Box::new(Does { tick, shut }));
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, does as isize);
        SetTimer(hwnd, TIMER_ID, ms, std::ptr::null());
    }
    Some(hwnd)
}

pub fn resize(hwnd: Hwnd, width: i32, height: i32) {
    let flags = SWP_NOZORDER | SWP_NOMOVE | SWP_NOACTIVATE;
    unsafe { SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, width, height, flags) };
}

/// Whether a person can see `hwnd`: it and all it is in are shown.
pub fn shown(hwnd: Hwnd) -> bool {
    unsafe { IsWindowVisible(hwnd) != 0 }
}

/// Takes `hwnd` out of the window it is in, unseen and belonging to
/// nobody, so that it does not go when that does. `uncover` puts it
/// back.
pub fn aside(hwnd: Hwnd) {
    unsafe {
        // In this order: it is a child until it has no parent.
        SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_CHILD | WS_CLIPCHILDREN) as isize);
        SetParent(hwnd, std::ptr::null_mut());
        SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_POPUP | WS_CLIPCHILDREN) as isize);
    }
}

/// Whether there is such a window still.
pub fn is_there(hwnd: Hwnd) -> bool {
    unsafe { IsWindow(hwnd) != 0 }
}

/// Takes `hwnd` out of `parent` and over the whole of the screen that
/// is on. It belongs to the host's window still, so it stays over it,
/// and goes when that goes. In a window nobody can see it is not shown
/// either. The size it now has, or nothing where it stayed as it was.
pub fn cover(hwnd: Hwnd, parent: Hwnd) -> Option<(i32, i32)> {
    let mut info = MonitorInfo {
        size: size_of::<MonitorInfo>() as u32,
        ..MonitorInfo::default()
    };
    let owner = unsafe { GetAncestor(parent, GA_ROOT) };
    let monitor = unsafe { MonitorFromWindow(owner, NEAREST) };
    if owner.is_null() || unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    let [left, top, right, bottom] = info.whole;
    let size = (right - left, bottom - top);
    let seen = if shown(parent) { WS_VISIBLE } else { 0 };
    unsafe {
        // In this order: it is a child until it has no parent.
        SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_CHILD | WS_CLIPCHILDREN) as isize);
        SetParent(hwnd, std::ptr::null_mut());
        let style = WS_POPUP | WS_CLIPCHILDREN | seen;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner as isize);
        let flags = SWP_FRAMECHANGED;
        SetWindowPos(hwnd, std::ptr::null_mut(), left, top, size.0, size.1, flags);
    }
    Some(size)
}

/// Puts `hwnd` back in `parent`, `size` large.
pub fn uncover(hwnd: Hwnd, parent: Hwnd, size: (i32, i32)) {
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, 0);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_CHILD | WS_CLIPCHILDREN) as isize);
        SetParent(hwnd, parent);
        let style = WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        let flags = SWP_NOZORDER | SWP_FRAMECHANGED;
        SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, size.0, size.1, flags);
    }
}

/// The room on the screen the pointer is on, which is where a window
/// about to open most likely will: less the taskbar, in real pixels.
pub fn screen() -> Option<(u32, u32)> {
    let mut at = Point { x: 0, y: 0 };
    let mut info = MonitorInfo {
        size: size_of::<MonitorInfo>() as u32,
        ..MonitorInfo::default()
    };
    let told = unsafe {
        // With no pointer to be had it is the first screen.
        GetCursorPos(&mut at);
        GetMonitorInfoW(MonitorFromPoint(at, NEAREST), &mut info) != 0
    };
    let [left, top, right, bottom] = info.work;
    let room = |from: i32, to: i32| u32::try_from(to - from).ok().filter(|v| *v > 0);
    told.then_some((room(left, right)?, room(top, bottom)?))
}

/// Gives keyboard focus to `hwnd`, a window of this thread.
pub fn focus(hwnd: Hwnd) {
    unsafe { SetFocus(hwnd) };
}

/// Stops the timer and destroys the window, which frees its tick.
pub fn destroy(hwnd: Hwnd) {
    unsafe {
        KillTimer(hwnd, TIMER_ID);
        DestroyWindow(hwnd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::HostWindow;
    use std::cell::Cell;
    use std::rc::Rc;

    windows_link::link!("user32.dll" "system" fn GetParent(hwnd: Hwnd) -> Hwnd);
    windows_link::link!("user32.dll" "system" fn GetWindowRect(hwnd: Hwnd, to: *mut [i32; 4]) -> i32);
    windows_link::link!("user32.dll" "system" fn IsWindow(hwnd: Hwnd) -> i32);
    windows_link::link!("user32.dll" "system" fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize);

    fn size_of_window(hwnd: Hwnd) -> (i32, i32) {
        let mut at = [0; 4];
        assert!(unsafe { GetWindowRect(hwnd, &mut at) } != 0);
        (at[2] - at[0], at[3] - at[1])
    }

    #[test]
    fn a_window_covers_the_screen_its_host_is_on_and_goes_back_where_it_was() {
        let host = HostWindow::open();
        let asked = Rc::new(Cell::new(0));
        let count = asked.clone();
        let shut = Box::new(move || count.set(count.get() + 1));
        let hwnd = create(host.hwnd(), 480, 300, 1000, Box::new(|| {}), shut).unwrap();
        assert_eq!(unsafe { GetAncestor(hwnd, GA_ROOT) }, host.hwnd());

        let size = cover(hwnd, host.hwnd()).expect("a screen to cover");
        assert!(size.0 >= 640 && size.1 >= 480, "{size:?}");
        assert_eq!(size_of_window(hwnd), size);
        // A window of its own that the host's owns, and as unseen as
        // that is.
        assert_eq!(unsafe { GetAncestor(hwnd, GA_ROOT) }, hwnd);
        assert_eq!(unsafe { GetParent(hwnd) }, host.hwnd());
        assert!(!shown(hwnd));
        // Asked to shut by a key it says so, and stays.
        unsafe { SendMessageW(hwnd, WM_CLOSE, 0, 0) };
        assert_eq!((asked.get(), unsafe { IsWindow(hwnd) } != 0), (1, true));

        uncover(hwnd, host.hwnd(), (500, 320));
        assert_eq!(size_of_window(hwnd), (500, 320));
        assert_eq!(unsafe { GetAncestor(hwnd, GA_ROOT) }, host.hwnd());
        destroy(hwnd);
    }

    #[test]
    fn a_window_over_the_screen_goes_with_its_host_s() {
        let host = HostWindow::open();
        let hwnd = create(
            host.hwnd(),
            480,
            300,
            1000,
            Box::new(|| {}),
            Box::new(|| {}),
        )
        .unwrap();
        cover(hwnd, host.hwnd()).expect("a screen to cover");

        drop(host);
        assert_eq!(unsafe { IsWindow(hwnd) }, 0);
    }
}
