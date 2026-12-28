//! An instrument for the tests to put in a chain that has three
//! outputs, in both formats: nothing on its first, one on its second
//! and two on its third, which is one channel. They are the two plugins
//! that `kit-hold` holds itself to the rules with.

use clap_sys::entry::clap_plugin_entry;
use clap_sys::factory::plugin_factory::{CLAP_PLUGIN_FACTORY_ID, clap_plugin_factory};
use clap_sys::host::clap_host;
use clap_sys::plugin::{clap_plugin, clap_plugin_descriptor};
use clap_sys::version::CLAP_VERSION;
use std::ffi::{CStr, c_char, c_void};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

#[allow(dead_code)]
// The same types are signed or not by the system.
#[allow(clippy::unnecessary_cast, clippy::useless_conversion)]
#[path = "../../../kit/hold/tests/awkward/mod.rs"]
mod awkward;
#[allow(dead_code)]
#[path = "../../../kit/hold/tests/strict/mod.rs"]
mod strict;

const DRUMS: strict::Kind = strict::Kind {
    ins: &[],
    more: &[2, 1],
    instrument: true,
    dialects: clap_sys::ext::note_ports::CLAP_NOTE_DIALECT_MIDI,
};

unsafe extern "C" fn count(_: *const clap_plugin_factory) -> u32 {
    1
}

unsafe extern "C" fn descriptor(
    _: *const clap_plugin_factory,
    _: u32,
) -> *const clap_plugin_descriptor {
    strict::described(&DRUMS)
}

unsafe extern "C" fn create(
    _: *const clap_plugin_factory,
    host: *const clap_host,
    _: *const c_char,
) -> *const clap_plugin {
    let seen = Arc::new(strict::Seen::default());
    *seen.kind.lock().unwrap() = DRUMS;
    strict::make(host, &seen)
}

static FACTORY: clap_plugin_factory = clap_plugin_factory {
    get_plugin_count: Some(count),
    get_plugin_descriptor: Some(descriptor),
    create_plugin: Some(create),
};

unsafe extern "C" fn init(_: *const c_char) -> bool {
    true
}

unsafe extern "C" fn deinit() {}

unsafe extern "C" fn factory(id: *const c_char) -> *const c_void {
    match !id.is_null() && unsafe { CStr::from_ptr(id) } == CLAP_PLUGIN_FACTORY_ID {
        true => (&raw const FACTORY).cast(),
        false => std::ptr::null(),
    }
}

#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static clap_entry: clap_plugin_entry = clap_plugin_entry {
    clap_version: CLAP_VERSION,
    init: Some(init),
    deinit: Some(deinit),
    get_factory: Some(factory),
};

// It has nothing to be alone from.
#[unsafe(no_mangle)]
extern "C" fn dap_alone() {}

#[cfg(target_os = "linux")]
#[unsafe(no_mangle)]
extern "system" fn ModuleEntry(_: *mut c_void) -> bool {
    true
}

#[cfg(target_os = "linux")]
#[unsafe(no_mangle)]
extern "system" fn ModuleExit() -> bool {
    true
}

#[unsafe(no_mangle)]
extern "system" fn GetPluginFactory() -> *mut c_void {
    let seen = Arc::new(awkward::Seen::default());
    seen.takes.store(awkward::NOTHING, Relaxed);
    *seen.more.lock().unwrap() = vec![("Kick", 2), ("Hat", 1)];
    awkward::Maker::made(&seen).into_raw().cast()
}
