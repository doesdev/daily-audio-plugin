//! A held VST3's own editor.

use super::context::{self, Context};
use super::held::Made;
use crate::Refused;
use crate::editor::Shows;
use ::vst3::Steinberg::Vst::IEditControllerTrait;
use ::vst3::Steinberg::*;
use ::vst3::{ComPtr, ComWrapper};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::rc::Rc;

/// What a window is on this system, as a plugin is told of one. On
/// Linux it would also want the host to wake it, which nothing here
/// does yet, so there it has none.
#[cfg(windows)]
pub const KIND: Option<FIDString> = Some(kPlatformTypeHWND);
#[cfg(target_os = "macos")]
pub const KIND: Option<FIDString> = Some(kPlatformTypeNSView);
#[cfg(not(any(windows, target_os = "macos")))]
pub const KIND: Option<FIDString> = None;

struct Shown {
    view: RefCell<Option<ComPtr<IPlugView>>>,
    context: ComWrapper<Context>,
    // Whether it is in a window.
    is_in: Cell<bool>,
}

fn wide_and_high(rect: &ViewRect) -> (u32, u32) {
    let long = |from: i32, to: i32| u32::try_from(to.saturating_sub(from)).unwrap_or(0);
    (long(rect.left, rect.right), long(rect.top, rect.bottom))
}

fn rect((w, h): (u32, u32)) -> ViewRect {
    ViewRect {
        left: 0,
        top: 0,
        right: i32::try_from(w).unwrap_or(i32::MAX),
        bottom: i32::try_from(h).unwrap_or(i32::MAX),
    }
}

pub fn open(made: &Made) -> Result<Rc<dyn Shows>, Refused> {
    let (kind, controller) = KIND
        .zip(made.controller.as_ref())
        .ok_or(Refused::NoEditor)?;
    made.context.marks.forget_editor();
    let view = unsafe { controller.createView(Vst::ViewType::kEditor) };
    let view = unsafe { ComPtr::from_raw(view) }.ok_or(Refused::NoEditor)?;
    if unsafe { view.isPlatformTypeSupported(kind) } != kResultTrue {
        return Err(Refused::NoEditor);
    }
    unsafe { view.setFrame(context::at(&made.context)) };
    Ok(Rc::new(Shown {
        view: RefCell::new(Some(view)),
        context: made.context.clone(),
        is_in: Cell::new(false),
    }))
}

impl Shown {
    // Not kept hold of while the plugin is asked: it may answer by
    // asking something of its host.
    fn view(&self) -> Option<ComPtr<IPlugView>> {
        self.view.borrow().clone()
    }

    fn sized(&self, view: &ComPtr<IPlugView>, size: (u32, u32)) -> bool {
        unsafe { view.onSize(&mut rect(size)) == kResultOk }
    }
}

impl Shows for Shown {
    fn is_open(&self) -> bool {
        self.view.borrow().is_some()
    }

    fn close(&self) {
        let Some(view) = self.view.take() else {
            return;
        };
        unsafe {
            view.setFrame(std::ptr::null_mut());
            if self.is_in.replace(false) {
                view.removed();
            }
        }
    }

    fn size(&self) -> Option<(u32, u32)> {
        let mut size = rect((0, 0));
        let answer = unsafe { self.view()?.getSize(&mut size) };
        (answer == kResultOk).then(|| wide_and_high(&size))
    }

    fn is_sizable(&self) -> bool {
        let view = self.view();
        view.is_some_and(|view| unsafe { view.canResize() } == kResultTrue)
    }

    fn scaled(&self, scale: f64) {
        let view = self.view();
        if let Some(view) = view.and_then(|v| v.cast::<IPlugViewContentScaleSupport>()) {
            unsafe { view.setContentScaleFactor(scale as f32) };
        }
    }

    fn put_in(&self, window: *mut c_void) -> Result<(), Refused> {
        let (view, kind) = self.view().zip(KIND).ok_or(Refused::NoEditor)?;
        let was = self.size();
        if unsafe { view.attached(window, kind) } != kResultOk {
            return Err(Refused::WouldNotShow);
        }
        // It may have been let go of while it was put there, when it was
        // in no window yet to be taken from.
        if !self.is_open() {
            unsafe { view.removed() };
            return Err(Refused::NoEditor);
        }
        self.is_in.set(true);
        // Some know how large they are only once they are in a window,
        // and say so only when they are asked.
        if let Some(now) = self.size().filter(|now| Some(*now) != was) {
            self.context.marks.ask_size(now);
        }
        Ok(())
    }

    fn resize(&self, size: (u32, u32)) -> Option<(u32, u32)> {
        let view = self.view()?;
        let mut near = rect(size);
        let answer = unsafe { view.checkSizeConstraint(&mut near) };
        let size = match answer == kResultOk {
            true => wide_and_high(&near),
            false => size,
        };
        self.sized(&view, size).then_some(size)
    }

    // It is not another size until its host says that it is.
    fn wants(&self) -> Option<(u32, u32)> {
        let wants = self.context.marks.wants()?;
        self.sized(&self.view()?, wants);
        Some(wants)
    }

    fn is_gone(&self) -> bool {
        self.context.marks.is_gone()
    }
}
