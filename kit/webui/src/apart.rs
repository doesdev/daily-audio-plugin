//! A window apart from the host's, for an editor that is not a page of
//! ours: over the window it was opened from, and shut with it.

use crate::Hwnd;
use crate::window::{WndClassW, module, wide};
use std::cell::Cell;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;

/// What happens to one, told on its own thread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Of {
    /// A person has made it this size inside, in dots.
    Sized(u32, u32),
    /// It is on a screen that shows things at another size.
    Scaled(f64),
    /// It is about to go, and what is in it with it.
    Shut,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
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
windows_link::link!("user32.dll" "system" fn SetWindowPos(
    hwnd: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, h: i32, flags: u32
) -> i32);
windows_link::link!("user32.dll" "system" fn ShowWindow(hwnd: Hwnd, how: i32) -> i32);
windows_link::link!("user32.dll" "system" fn SetForegroundWindow(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn GetActiveWindow() -> Hwnd);
windows_link::link!("user32.dll" "system" fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32);
windows_link::link!("user32.dll" "system" fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32);
windows_link::link!("user32.dll" "system" fn GetDpiForWindow(hwnd: Hwnd) -> u32);
windows_link::link!("user32.dll" "system" fn AdjustWindowRectExForDpi(
    rect: *mut Rect, style: u32, menu: i32, ex_style: u32, dpi: u32
) -> i32);
windows_link::link!("user32.dll" "system" fn LoadCursorW(instance: *mut c_void, name: usize) -> *mut c_void);

const WS_POPUP: u32 = 0x8000_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const GWL_STYLE: i32 = -16;
const GWLP_USERDATA: i32 = -21;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_NCDESTROY: u32 = 0x0082;
const WM_DPICHANGED: u32 = 0x02E0;
const SIZE_MINIMIZED: usize = 1;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SW_SHOW: i32 = 5;
const ARROW: usize = 32512;
const DOTS: f64 = 96.0;

type Does = Rc<dyn Fn(Of)>;

struct Inside {
    does: Does,
    open: Rc<Cell<bool>>,
}

fn class_name() -> &'static [u16] {
    static NAME: OnceLock<Vec<u16>> = OnceLock::new();
    NAME.get_or_init(|| wide("kit-apart"))
}

unsafe extern "system" fn wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    let inside = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut Inside;
    if inside.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, w, l) };
    }
    // A copy, as what is done may shut the window it is done for.
    let does = unsafe { (*inside).does.clone() };
    match msg {
        WM_SIZE if w != SIZE_MINIMIZED => {
            does(Of::Sized((l & 0xFFFF) as u32, (l >> 16 & 0xFFFF) as u32));
        }
        WM_DPICHANGED => {
            does(Of::Scaled((w & 0xFFFF) as f64 / DOTS));
            let to = unsafe { &*(l as *const Rect) };
            let (wide, tall) = (to.right - to.left, to.bottom - to.top);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            let top = std::ptr::null_mut();
            unsafe { SetWindowPos(hwnd, top, to.left, to.top, wide, tall, flags) };
        }
        // Told before the windows in it go, so an editor is let go of
        // while its own is still there. Asked to shut, a window does.
        WM_DESTROY => {
            unsafe { (*inside).open.set(false) };
            does(Of::Shut);
        }
        WM_NCDESTROY => {
            unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
            drop(unsafe { Box::from_raw(inside) });
            return unsafe { DefWindowProcW(hwnd, msg, w, l) };
        }
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    0
}

fn register() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        let mut class = WndClassW::plain(wndproc, class_name());
        class.points_with(unsafe { LoadCursorW(std::ptr::null_mut(), ARROW) });
        unsafe { RegisterClassW(&class) };
    });
}

pub(crate) fn unregister() {
    unsafe { UnregisterClassW(class_name().as_ptr(), module()) };
}

/// A window of its own. It is shut when this is dropped, and may have
/// been before: by a person, or with the window it belongs to.
pub struct Apart {
    hwnd: Hwnd,
    open: Rc<Cell<bool>>,
}

/// The window of this thread's that a person is working in, for one
/// opened from it to stay above.
pub fn active() -> Option<Hwnd> {
    let hwnd = unsafe { GetActiveWindow() };
    (!hwnd.is_null()).then_some(hwnd)
}

impl Apart {
    /// One called `title`, over `owner`, not yet shown. What happens
    /// to it is told to `does`.
    pub fn open(owner: Option<Hwnd>, title: &str, does: impl Fn(Of) + 'static) -> Option<Self> {
        register();
        let owner = owner.unwrap_or(std::ptr::null_mut());
        let mut over = Rect::default();
        if !owner.is_null() {
            unsafe { GetWindowRect(owner, &mut over) };
        }
        let title = wide(title);
        let style = WS_POPUP | WS_CLIPCHILDREN | WS_CAPTION | WS_SYSMENU;
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class_name().as_ptr(),
                title.as_ptr(),
                style,
                over.left + 40,
                over.top + 60,
                640,
                400,
                owner,
                std::ptr::null_mut(),
                module(),
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return None;
        }
        let open = Rc::new(Cell::new(true));
        let inside = Box::new(Inside {
            does: Rc::new(does),
            open: open.clone(),
        });
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(inside) as isize);
        }
        Some(Self { hwnd, open })
    }

    pub fn hwnd(&self) -> Hwnd {
        self.hwnd
    }

    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// How many times their size things are shown on its screen.
    pub fn scale(&self) -> f64 {
        match self.is_open() {
            true => unsafe { GetDpiForWindow(self.hwnd) }.max(1) as f64 / DOTS,
            false => 1.0,
        }
    }

    /// How large it is inside, in dots.
    pub fn size(&self) -> (u32, u32) {
        let mut rect = Rect::default();
        if self.is_open() {
            unsafe { GetClientRect(self.hwnd, &mut rect) };
        }
        (rect.right as u32, rect.bottom as u32)
    }

    /// Makes it this size inside.
    pub fn resize(&self, (w, h): (u32, u32)) {
        if !self.is_open() || self.size() == (w, h) {
            return;
        }
        let mut rect = Rect {
            right: w as i32,
            bottom: h as i32,
            ..Rect::default()
        };
        let flags = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
        let top = std::ptr::null_mut();
        unsafe {
            let style = GetWindowLongPtrW(self.hwnd, GWL_STYLE) as u32;
            AdjustWindowRectExForDpi(&mut rect, style, 0, 0, GetDpiForWindow(self.hwnd));
            let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
            SetWindowPos(self.hwnd, top, 0, 0, w, h, flags);
        }
    }

    /// Whether a person can take it by its edge.
    pub fn set_sizable(&self, on: bool) {
        if !self.is_open() {
            return;
        }
        let size = self.size();
        unsafe {
            let was = GetWindowLongPtrW(self.hwnd, GWL_STYLE) as u32;
            let style = match on {
                true => was | WS_THICKFRAME,
                false => was & !WS_THICKFRAME,
            };
            SetWindowLongPtrW(self.hwnd, GWL_STYLE, style as isize);
        }
        self.resize((size.0 + 1, size.1));
        self.resize(size);
    }

    /// Shows it, over the others.
    pub fn show(&self) {
        if self.is_open() {
            unsafe {
                ShowWindow(self.hwnd, SW_SHOW);
                SetForegroundWindow(self.hwnd);
            }
        }
    }

    pub fn shut(&self) {
        if self.is_open() {
            unsafe { DestroyWindow(self.hwnd) };
        }
    }
}

impl Drop for Apart {
    fn drop(&mut self) {
        self.shut();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::HostWindow;
    use std::cell::RefCell;

    type Told = Rc<RefCell<Vec<Of>>>;

    fn opened(owner: Option<Hwnd>) -> (Apart, Told) {
        let told = Told::default();
        let hears = told.clone();
        let apart = Apart::open(owner, "Kit Valve", move |of| hears.borrow_mut().push(of));
        (apart.unwrap(), told)
    }

    #[test]
    fn it_is_the_size_it_is_told_to_be_inside() {
        let (apart, told) = opened(None);
        for (sizable, size) in [(false, (500, 300)), (true, (700, 420))] {
            apart.set_sizable(sizable);
            told.borrow_mut().clear();
            apart.resize(size);
            assert_eq!(apart.size(), size);
            assert_eq!(*told.borrow(), [Of::Sized(size.0, size.1)]);
        }
        assert!(apart.scale() >= 1.0);
    }

    #[test]
    fn it_says_it_is_shut_once_and_then_does_nothing() {
        let (apart, told) = opened(None);
        apart.shut();
        apart.shut();
        apart.resize((300, 300));
        apart.show();
        assert!(!apart.is_open());
        drop(apart);
        assert_eq!(*told.borrow(), [Of::Shut]);
    }

    #[test]
    fn it_goes_with_the_window_it_was_opened_from() {
        let host = HostWindow::open();
        let (apart, told) = opened(Some(host.hwnd()));
        drop(host);
        assert!(!apart.is_open());
        assert_eq!(told.borrow().last(), Some(&Of::Shut));
    }

    #[test]
    fn what_is_told_may_shut_it() {
        let slot: Rc<RefCell<Option<Apart>>> = Rc::default();
        let inside = slot.clone();
        let apart = Apart::open(None, "", move |of| {
            if of == Of::Sized(300, 300) {
                let taken = inside.borrow_mut().take();
                drop(taken);
            }
        });
        let hwnd = apart.as_ref().unwrap().hwnd();
        *slot.borrow_mut() = apart;
        let flags = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
        let mut rect = Rect {
            right: 300,
            bottom: 300,
            ..Rect::default()
        };
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            AdjustWindowRectExForDpi(&mut rect, style, 0, 0, GetDpiForWindow(hwnd));
            let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
            SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, w, h, flags);
        }
        assert!(slot.borrow().is_none());
    }
}
