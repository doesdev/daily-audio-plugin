//! Where in a project the host says a plugin is: the project, its
//! track, and what lies between. A draft of the format's, so the few
//! hosts that have it may drop it, and nothing rests on it alone.

use crate::instance::Core;
use clap_sys::plugin::clap_plugin;
use std::ffi::{CStr, c_char};

pub const PLACE: &CStr = c"clap.project-location/2";
const PROJECT: u32 = 1;

/// One step of the way from the project to the plugin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Step {
    pub flags: u64,
    pub kind: u32,
    pub track_kind: u32,
    pub index: u32,
    pub id: [c_char; 1024],
    pub name: [c_char; 256],
    pub color: [u8; 4],
}

#[repr(C)]
pub struct Placed {
    pub set: Option<unsafe extern "C" fn(*const clap_plugin, *const Step, u32)>,
}

pub static PLACED: Placed = Placed { set: Some(set) };

unsafe extern "C" fn set(plugin: *const clap_plugin, path: *const Step, count: u32) {
    let Some(core) = (unsafe { Core::from(plugin) }).filter(|_| !path.is_null()) else {
        return;
    };
    let steps = unsafe { std::slice::from_raw_parts(path, count as usize) };
    let Some(project) = steps.iter().find(|step| step.kind == PROJECT) else {
        return;
    };
    // Whatever the host wrote, it ends inside the buffer.
    let name: Vec<u8> = project
        .name
        .iter()
        .map(|c| *c as u8)
        .take_while(|c| *c != 0)
        .collect();
    let name = String::from_utf8_lossy(&name).trim().to_string();
    if !name.is_empty() {
        core.songs.told(name);
    }
}
