//! What one of ours and a host of ours say to each other that the
//! format has no words for. Any other host is asked, says it knows
//! nothing of it, and all is as it was.

use crate::instance::Core;
use clap_sys::plugin::clap_plugin;
use std::ffi::CStr;

/// A host that offers this has made the plugin as a copy of another,
/// to stand in for it or to be tried on. It keeps quiet
/// (`kit::Links::keep_quiet`).
pub const COPY: &CStr = c"dev.doesdev.dap.copy/1";
/// Which instance it is: `Who`, of the plugin.
pub const WHO: &CStr = c"dev.doesdev.dap.who/1";

#[repr(C)]
pub struct Who {
    /// The number the others know it by while it lives.
    pub uid: Option<unsafe extern "C" fn(*const clap_plugin) -> u64>,
}

unsafe extern "C" fn uid(plugin: *const clap_plugin) -> u64 {
    unsafe { Core::from(plugin) }.map_or(0, |core| core.shared.scope().links.own())
}

pub(crate) static SAYS_WHO: Who = Who { uid: Some(uid) };
