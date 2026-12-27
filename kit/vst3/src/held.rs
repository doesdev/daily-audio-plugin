//! What one of ours and a host of ours say to each other that the
//! format has no words for. Any other host is asked, says it knows
//! nothing of it, and all is as it was.

use crate::connect::is_named;
use kit::Scope;
use std::ffi::{CStr, c_void};
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{ComPtr, ComRef, Interface, uid};

/// A host that makes one of these when it is asked has made the plugin
/// as a copy of another, to stand in for it or to be tried on. It keeps
/// quiet (`kit::Links::keep_quiet`).
pub const COPY: TUID = uid(0x2E8B_6A41, 0x9C0D_4F57, 0xA2D3_71E6, 0x5B90_C81F);
/// A message to the audio side, which asks which instance it is.
pub const WHO: &CStr = c"dev.doesdev.dap.who/1";
/// Where in the message it says: the number the others know it by
/// while it lives.
pub const UID: &CStr = c"uid";

pub(crate) fn is_copy(context: *mut FUnknown) -> bool {
    let host = unsafe { ComRef::from_raw(context) };
    let Some(host) = host.and_then(|host| host.cast::<IHostApplication>()) else {
        return false;
    };
    let (mut cid, mut obj) = (COPY, std::ptr::null_mut::<c_void>());
    let iid = FUnknown::IID.as_ptr().cast::<TUID>().cast_mut();
    let made = unsafe { host.createInstance(&mut cid, iid, &mut obj) };
    // Whatever was made is let go of again: that it was is the answer.
    let token = unsafe { ComPtr::from_raw(obj.cast::<FUnknown>()) };
    made == kResultOk && token.is_some()
}

/// What the host goes by.
pub(crate) fn name(context: *mut FUnknown) -> Option<String> {
    let host = unsafe { ComRef::from_raw(context) }?.cast::<IHostApplication>()?;
    let mut name: String128 = [0; 128];
    let said = unsafe { host.getName(&mut name) } == kResultOk;
    let long = name.iter().position(|c| *c == 0).unwrap_or(name.len());
    let name = name[..long].iter().map(|c| *c as u16).collect::<Vec<_>>();
    said.then(|| String::from_utf16_lossy(&name))
}

/// Writes which instance `scope` is of into a message that asks.
/// Whether it was one that does.
pub(crate) fn says_who(message: *mut IMessage, scope: &Scope) -> bool {
    let message = unsafe { ComRef::from_raw(message) };
    let Some(message) = message.filter(|message| is_named(message, WHO)) else {
        return false;
    };
    let list = unsafe { ComRef::from_raw(message.getAttributes()) };
    let own = scope.links.own() as i64;
    list.is_some_and(|list| unsafe { list.setInt(UID.as_ptr(), own) } == kResultOk)
}
