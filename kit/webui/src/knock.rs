//! A way to a thread from any other: a window of no size that nobody
//! sees, on the thread that made it, which is told and does one
//! thing. For a format that has no way of its own for a plugin to ask
//! to be called on the host's thread.

use crate::window::{Hwnd, WndClassW, module, wide};
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::ThreadId;

windows_link::link!("user32.dll" "system" fn RegisterClassW(class: *const WndClassW) -> u16);
windows_link::link!("user32.dll" "system" fn UnregisterClassW(name: *const u16, instance: *mut c_void) -> i32);
windows_link::link!("user32.dll" "system" fn CreateWindowExW(
    ex_style: u32, class: *const u16, title: *const u16, style: u32,
    x: i32, y: i32, w: i32, h: i32,
    parent: Hwnd, menu: *mut c_void, instance: *mut c_void, param: *const c_void
) -> Hwnd);
windows_link::link!("user32.dll" "system" fn DestroyWindow(hwnd: Hwnd) -> i32);
windows_link::link!("user32.dll" "system" fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize);
windows_link::link!("user32.dll" "system" fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32);
windows_link::link!("user32.dll" "system" fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize);
windows_link::link!("user32.dll" "system" fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize);

const GWLP_USERDATA: i32 = -21;
const WM_NCDESTROY: u32 = 0x0082;
const KNOCKED: u32 = 0x8000;
const GO: u32 = 0x8001;
// The parent of a window that is only sent messages.
const MESSAGES_ONLY: isize = -3;

type Does = Rc<dyn Fn()>;

fn class_name() -> &'static [u16] {
    static NAME: OnceLock<Vec<u16>> = OnceLock::new();
    NAME.get_or_init(|| wide("kit-knock"))
}

unsafe extern "system" fn wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    let does = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut Does;
    match msg {
        KNOCKED if !does.is_null() => {
            // A copy: it may run messages of its own, and the window
            // go under it.
            let does = unsafe { (*does).clone() };
            does();
            0
        }
        GO => {
            unsafe { DestroyWindow(hwnd) };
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

fn register() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        let class = WndClassW::plain(wndproc, class_name());
        unsafe { RegisterClassW(&class) };
    });
}

pub(crate) fn unregister() {
    unsafe { UnregisterClassW(class_name().as_ptr(), module()) };
}

/// Held on the thread that is to be reached.
pub struct Knock {
    made: ThreadId,
    knocker: Knocker,
}

/// Held anywhere: knocks for as long as the `Knock` it came from is
/// there, and does nothing after.
#[derive(Clone)]
pub struct Knocker(Arc<Mutex<Option<isize>>>);

impl Knock {
    /// Has `does` done on this thread, by its message loop, each time
    /// a knocker knocks.
    pub fn new(does: impl Fn() + 'static) -> Option<Self> {
        register();
        let title = wide("");
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class_name().as_ptr(),
                title.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                MESSAGES_ONLY as Hwnd,
                std::ptr::null_mut(),
                module(),
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return None;
        }
        let does: Does = Rc::new(does);
        let does = Box::into_raw(Box::new(does));
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, does as isize) };
        Some(Self {
            made: std::thread::current().id(),
            knocker: Knocker(Arc::new(Mutex::new(Some(hwnd as isize)))),
        })
    }

    pub fn knocker(&self) -> Knocker {
        self.knocker.clone()
    }
}

impl Knocker {
    pub fn knock(&self) {
        // Held while it is sent, so the window is there to get it.
        if let Ok(hwnd) = self.0.lock()
            && let Some(hwnd) = *hwnd
        {
            unsafe { PostMessageW(hwnd as Hwnd, KNOCKED, 0, 0) };
        }
    }
}

impl Drop for Knock {
    fn drop(&mut self) {
        let Some(hwnd) = self.knocker.0.lock().ok().and_then(|mut h| h.take()) else {
            return;
        };
        // Only the thread that made a window may end it.
        match std::thread::current().id() == self.made {
            true => unsafe { DestroyWindow(hwnd as Hwnd) },
            false => unsafe { PostMessageW(hwnd as Hwnd, GO, 0, 0) },
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::pump;
    use std::cell::RefCell;

    #[test]
    fn a_knock_from_any_thread_is_answered_on_the_one_that_made_it() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let see = seen.clone();
        let knock = Knock::new(move || {
            see.borrow_mut().push(std::thread::current().id());
        })
        .unwrap();
        let knocker = knock.knocker();
        let there = knocker.clone();
        std::thread::spawn(move || (0..2).for_each(|_| there.knock()))
            .join()
            .unwrap();
        assert!(seen.borrow().is_empty(), "not before its messages are run");
        pump(5);
        assert_eq!(*seen.borrow(), [std::thread::current().id(); 2]);

        // One it had not got to when it went is not answered, and what
        // it held is let go.
        knocker.knock();
        drop(knock);
        knocker.knock();
        pump(5);
        assert_eq!(seen.borrow().len(), 2);
        assert_eq!(Rc::strong_count(&seen), 1);
    }

    #[test]
    fn it_may_go_while_it_is_being_answered() {
        let held: Rc<RefCell<Option<Knock>>> = Rc::default();
        let mine = held.clone();
        let count = Rc::new(RefCell::new(0));
        let counted = count.clone();
        let knock = Knock::new(move || {
            mine.borrow_mut().take();
            *counted.borrow_mut() += 1;
        });
        *held.borrow_mut() = knock;
        let knocker = held.borrow().as_ref().unwrap().knocker();
        knocker.knock();
        knocker.knock();
        pump(5);
        assert_eq!(*count.borrow(), 1);
        assert_eq!(Rc::strong_count(&count), 1);
    }
}
