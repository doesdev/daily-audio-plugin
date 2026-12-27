//! What a held VST3 is told of its host, and what it asks of it
//! (`crate::marks`).

use super::notes::{Attributes, Message};
use super::values::Values;
use super::write;
use crate::marks::*;
use crate::runs::{MOST, Moved, What};
use ::vst3::Steinberg::Vst::RestartFlags_ as Restart;
use ::vst3::Steinberg::Vst::*;
use ::vst3::Steinberg::*;
use ::vst3::{Class, ComWrapper, Interface, uid};
use std::ffi::{CStr, c_void};
use std::sync::{Arc, Mutex};

/// What only a host and a plugin of ours say to each other, as
/// `kit_vst3::held` has it: that it is a copy, and which one it is.
pub const COPY: TUID = uid(0x2E8B_6A41, 0x9C0D_4F57, 0xA2D3_71E6, 0x5B90_C81F);
pub const WHO: &CStr = c"dev.doesdev.dap.who/1";
pub const UID: &CStr = c"uid";

/// A setting moved in the plugin's editor, from 0 to 1, that the half
/// that plays has yet to be told.
#[derive(Clone, Copy)]
pub struct Edit {
    pub moved: Moved,
    // Whether whoever holds the plugin has been told already.
    pub told: bool,
}

/// One plugin's host.
#[derive(Default)]
pub struct Context {
    pub marks: Marks,
    pub edits: Mutex<Vec<Edit>>,
    // Whether what it holds is a copy of another.
    copy: bool,
    values: Mutex<Arc<Values>>,
}

impl Context {
    pub fn new(copy: bool) -> ComWrapper<Self> {
        ComWrapper::new(Self {
            copy,
            edits: Mutex::new(Vec::with_capacity(MOST)),
            ..Self::default()
        })
    }

    /// Where its settings are kept from here on.
    pub fn keep_in(&self, values: Arc<Values>) {
        *self.values.lock().unwrap_or_else(|e| e.into_inner()) = values;
    }

    fn edit(&self, id: u32, what: What) -> tresult {
        let mut edits = self.edits.lock().unwrap_or_else(|e| e.into_inner());
        // A drag that nothing is playing to hear is kept as where it
        // got to.
        let last = edits.iter_mut().rev().find(|e| e.moved.id == id);
        if let (What::To(_), Some(last)) = (what, last)
            && matches!(last.moved.what, What::To(_))
        {
            last.moved.what = what;
            last.told = false;
            return kResultOk;
        }
        if edits.len() == edits.capacity() {
            return kResultFalse;
        }
        edits.push(Edit {
            moved: Moved { id, what },
            told: false,
        });
        kResultOk
    }
}

impl Class for Context {
    type Interfaces = (
        IHostApplication,
        IComponentHandler,
        IComponentHandler2,
        IPlugFrame,
        IPlugInterfaceSupport,
    );
}

fn is(iid: &TUID, one: &[u8; 16]) -> bool {
    iid.iter().zip(one).all(|(a, b)| *a as u8 == *b)
}

impl IHostApplicationTrait for Context {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        match unsafe { name.as_mut() } {
            Some(name) => {
                write("Daily Audio Plugin", name);
                kResultOk
            }
            None => kInvalidArgument,
        }
    }

    unsafe fn createInstance(
        &self,
        cid: *mut TUID,
        _iid: *mut TUID,
        obj: *mut *mut c_void,
    ) -> tresult {
        let (Some(cid), Some(obj)) = (unsafe { cid.as_ref() }, unsafe { obj.as_mut() }) else {
            return kInvalidArgument;
        };
        *obj = if is(cid, &IMessage::IID) {
            Message::of(c"").into_raw().cast()
        } else if is(cid, &IAttributeList::IID) || (self.copy && *cid == COPY) {
            Attributes::of([]).into_raw().cast()
        } else {
            std::ptr::null_mut()
        };
        match obj.is_null() {
            true => kNoInterface,
            false => kResultOk,
        }
    }
}

impl IComponentHandlerTrait for Context {
    unsafe fn beginEdit(&self, id: ParamID) -> tresult {
        self.edit(id, What::Begin)
    }

    unsafe fn performEdit(&self, id: ParamID, value: ParamValue) -> tresult {
        if !value.is_finite() {
            return kInvalidArgument;
        }
        let value = value.clamp(0.0, 1.0);
        // It has it already, or it would not be saying so.
        let values = self.values.lock().unwrap_or_else(|e| e.into_inner());
        values.heard(id, value);
        drop(values);
        self.edit(id, What::To(value))
    }

    unsafe fn endEdit(&self, id: ParamID) -> tresult {
        self.edit(id, What::End)
    }

    unsafe fn restartComponent(&self, flags: i32) -> tresult {
        let asks = [
            (Restart::kReloadComponent, RESTART | SETTINGS | VALUES),
            (Restart::kIoChanged, RESTART),
            (Restart::kParamValuesChanged, VALUES),
            // By the format's rules it is only as late as it says once
            // it has been stopped and started.
            (Restart::kLatencyChanged, RESTART | LATENCY),
            (Restart::kParamTitlesChanged, SETTINGS | VALUES),
        ];
        let asked = asks.iter().filter(|(flag, _)| flags & *flag as i32 != 0);
        self.marks.ask(asked.fold(0, |all, (_, mark)| all | mark));
        kResultOk
    }
}

impl IComponentHandler2Trait for Context {
    unsafe fn setDirty(&self, state: TBool) -> tresult {
        if state != 0 {
            self.marks.ask(DIRTY);
        }
        kResultOk
    }

    unsafe fn requestOpenEditor(&self, _name: FIDString) -> tresult {
        kNotImplemented
    }

    unsafe fn startGroupEdit(&self) -> tresult {
        kResultOk
    }

    unsafe fn finishGroupEdit(&self) -> tresult {
        kResultOk
    }
}

impl IPlugFrameTrait for Context {
    unsafe fn resizeView(&self, _view: *mut IPlugView, size: *mut ViewRect) -> tresult {
        let Some(size) = (unsafe { size.as_ref() }) else {
            return kInvalidArgument;
        };
        let long = |from: i32, to: i32| u32::try_from(to.saturating_sub(from)).unwrap_or(0);
        self.marks
            .ask_size((long(size.left, size.right), long(size.top, size.bottom)));
        kResultOk
    }
}

impl IPlugInterfaceSupportTrait for Context {
    unsafe fn isPlugInterfaceSupported(&self, iid: *const TUID) -> tresult {
        let used = [
            &IComponent::IID,
            &IAudioProcessor::IID,
            &IEditController::IID,
            &IConnectionPoint::IID,
            &IMidiMapping::IID,
            &IUnitInfo::IID,
            &IPlugViewContentScaleSupport::IID,
            &ChannelContext::IInfoListener::IID,
        ];
        let iid = unsafe { iid.as_ref() };
        match iid.is_some_and(|iid| used.iter().any(|one| is(iid, one))) {
            true => kResultTrue,
            false => kResultFalse,
        }
    }
}

/// The host as one of the things it is, for a plugin to be handed. It
/// is good for as long as the host is.
pub fn at<I: Interface>(context: &ComWrapper<Context>) -> *mut I {
    context
        .as_com_ref::<I>()
        .map_or(std::ptr::null_mut(), |one| one.as_ptr())
}
