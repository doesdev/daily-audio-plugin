//! What a held plugin is told of its host, and what it asks of it.
//! Asking only leaves a mark: it may be done from any thread, and is
//! seen to when the plugin is next tended.

use clap_sys::ext::gui::{CLAP_EXT_GUI, clap_host_gui};
use clap_sys::ext::latency::{CLAP_EXT_LATENCY, clap_host_latency};
use clap_sys::ext::params::*;
use clap_sys::ext::state::{CLAP_EXT_STATE, clap_host_state};
use clap_sys::ext::tail::{CLAP_EXT_TAIL, clap_host_tail};
use clap_sys::ext::thread_check::{CLAP_EXT_THREAD_CHECK, clap_host_thread_check};
use clap_sys::ext::track_info::*;
use clap_sys::host::clap_host;
use clap_sys::plugin::clap_plugin;
use clap_sys::version::CLAP_VERSION;
use std::ffi::{CStr, c_char, c_void};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

pub const RESTART: u32 = 1;
pub const CALLBACK: u32 = 1 << 1;
pub const LATENCY: u32 = 1 << 2;
pub const DIRTY: u32 = 1 << 3;
pub const VALUES: u32 = 1 << 4;
pub const SETTINGS: u32 = 1 << 5;
pub const FLUSH: u32 = 1 << 6;

/// What only a host and a plugin of ours say to each other, as
/// `kit_clap::held` has it: that it is a copy, and which one it is.
pub const COPY: &CStr = c"dev.doesdev.dap.copy/1";
pub const WHO: &CStr = c"dev.doesdev.dap.who/1";

#[repr(C)]
pub struct Who {
    pub uid: Option<unsafe extern "C" fn(*const clap_plugin) -> u64>,
}

// It is there or it is not: there is nothing in it.
static COPIED: u8 = 1;

// A number for the thread this is on, for as long as it lives: where
// a byte of its own is. Asking allocates nothing, on any thread.
fn here() -> usize {
    thread_local!(static HERE: u8 = const { 0 });
    HERE.with(|byte| byte as *const u8 as usize)
}

/// One plugin's host. It stays where it is: the plugin has its address.
pub struct Host {
    raw: clap_host,
    main: usize,
    // The thread that is in one of its audio calls now, or nought.
    audio: AtomicUsize,
    asked: AtomicU32,
    track: Mutex<String>,
    /// Whether its editor has gone by itself.
    pub gone: AtomicBool,
    size: Mutex<Option<(u32, u32)>>,
    // Whether what it holds is a copy of another.
    copy: bool,
}

impl Host {
    pub fn new(copy: bool) -> Box<Self> {
        let mut host = Box::new(Self {
            raw: clap_host {
                clap_version: CLAP_VERSION,
                host_data: std::ptr::null_mut(),
                name: c"Daily Audio Plugin".as_ptr(),
                vendor: c"Daily Audio Plugin".as_ptr(),
                url: c"https://github.com/doesdev/daily-audio-plugin".as_ptr(),
                version: c"1".as_ptr(),
                get_extension: Some(extension),
                request_restart: Some(restart),
                request_process: Some(process),
                request_callback: Some(callback),
            },
            main: here(),
            audio: AtomicUsize::new(0),
            asked: AtomicU32::new(0),
            track: Mutex::default(),
            gone: AtomicBool::new(false),
            size: Mutex::default(),
            copy,
        });
        host.raw.host_data = &*host as *const Self as *mut c_void;
        host
    }

    pub fn raw(&self) -> *const clap_host {
        &self.raw
    }

    /// Does something of the audio thread's, wherever that is now.
    pub fn as_audio<T>(&self, f: impl FnOnce() -> T) -> T {
        let was = self.audio.swap(here(), Ordering::AcqRel);
        let done = f();
        self.audio.store(was, Ordering::Release);
        done
    }

    /// What has been asked since this was last called.
    pub fn take(&self) -> u32 {
        self.asked.swap(0, Ordering::AcqRel)
    }

    pub fn name_track(&self, name: &str) {
        *self.track.lock().unwrap_or_else(|e| e.into_inner()) = name.to_string();
    }

    /// The size its editor has asked for since this was last called.
    pub fn wants(&self) -> Option<(u32, u32)> {
        self.size.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Lets go of what an editor before this one asked for.
    pub fn forget_editor(&self) {
        self.wants();
        self.gone.store(false, Ordering::Release);
    }

    pub fn ask(&self, what: u32) {
        self.asked.fetch_or(what, Ordering::AcqRel);
    }

    unsafe fn from<'a>(host: *const clap_host) -> Option<&'a Self> {
        unsafe { (host.as_ref()?.host_data as *const Self).as_ref() }
    }
}

unsafe fn ask(host: *const clap_host, what: u32) {
    if let Some(host) = unsafe { Host::from(host) } {
        host.ask(what);
    }
}

unsafe extern "C" fn restart(host: *const clap_host) {
    unsafe { ask(host, RESTART) };
}

// What is held is always played, so there is nothing to wake.
unsafe extern "C" fn process(_: *const clap_host) {}

unsafe extern "C" fn callback(host: *const clap_host) {
    unsafe { ask(host, CALLBACK) };
}

static THREADS: clap_host_thread_check = clap_host_thread_check {
    is_main_thread: Some(is_main),
    is_audio_thread: Some(is_audio),
};

unsafe extern "C" fn is_audio(host: *const clap_host) -> bool {
    unsafe { Host::from(host) }.is_some_and(|h| h.audio.load(Ordering::Acquire) == here())
}

// While the thread that made it is playing it, as in a render, that is
// the audio thread and not this one.
unsafe extern "C" fn is_main(host: *const clap_host) -> bool {
    unsafe { Host::from(host) }.is_some_and(|h| h.main == here()) && !unsafe { is_audio(host) }
}

static LATE: clap_host_latency = clap_host_latency {
    changed: Some(late_changed),
};

unsafe extern "C" fn late_changed(host: *const clap_host) {
    unsafe { ask(host, LATENCY) };
}

static STATE: clap_host_state = clap_host_state {
    mark_dirty: Some(dirty),
};

unsafe extern "C" fn dirty(host: *const clap_host) {
    unsafe { ask(host, DIRTY) };
}

// How long it rings on is asked when it is wanted, and never kept.
static TAIL: clap_host_tail = clap_host_tail {
    changed: Some(process),
};

static PARAMS: clap_host_params = clap_host_params {
    rescan: Some(rescan),
    clear: Some(clear),
    request_flush: Some(flush),
};

unsafe extern "C" fn rescan(host: *const clap_host, flags: clap_param_rescan_flags) {
    let named = CLAP_PARAM_RESCAN_INFO | CLAP_PARAM_RESCAN_ALL;
    let what = match flags & named != 0 {
        true => VALUES | SETTINGS,
        false => VALUES,
    };
    unsafe { ask(host, what) };
}

// Whoever holds it looks its settings up afresh, and keeps nothing of
// one that has gone.
unsafe extern "C" fn clear(host: *const clap_host, _: u32, _: clap_param_clear_flags) {
    unsafe { ask(host, SETTINGS) };
}

unsafe extern "C" fn flush(host: *const clap_host) {
    unsafe { ask(host, FLUSH) };
}

static GUI: clap_host_gui = clap_host_gui {
    resize_hints_changed: Some(process),
    request_resize: Some(resize),
    request_show: Some(not_by_itself),
    request_hide: Some(not_by_itself),
    closed: Some(closed),
};

// A window is made the size that is asked for when it is next looked
// at, and the answer is yes: one has yet to be told no.
unsafe extern "C" fn resize(host: *const clap_host, w: u32, h: u32) -> bool {
    let Some(host) = (unsafe { Host::from(host) }).filter(|_| w > 0 && h > 0) else {
        return false;
    };
    *host.size.lock().unwrap_or_else(|e| e.into_inner()) = Some((w, h));
    true
}

// Its window is opened and shut by a person.
unsafe extern "C" fn not_by_itself(_: *const clap_host) -> bool {
    false
}

unsafe extern "C" fn closed(host: *const clap_host, _: bool) {
    if let Some(host) = unsafe { Host::from(host) } {
        host.gone.store(true, Ordering::Release);
    }
}

static TRACK: clap_host_track_info = clap_host_track_info { get: Some(track) };

unsafe extern "C" fn track(host: *const clap_host, info: *mut clap_track_info) -> bool {
    let (Some(host), Some(info)) = (unsafe { Host::from(host) }, unsafe { info.as_mut() }) else {
        return false;
    };
    let name = host.track.lock().unwrap_or_else(|e| e.into_inner());
    if name.is_empty() {
        return false;
    }

    // Cut short between two letters and not in the middle of one.
    let mut end = name.len().min(info.name.len() - 1);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    info.flags = CLAP_TRACK_INFO_HAS_TRACK_NAME;
    for (slot, byte) in info.name.iter_mut().zip(name[..end].bytes()) {
        *slot = byte as c_char;
    }
    info.name[end] = 0;
    true
}

unsafe extern "C" fn extension(host: *const clap_host, id: *const c_char) -> *const c_void {
    if id.is_null() {
        return std::ptr::null();
    }
    let id = unsafe { CStr::from_ptr(id) };
    let offered: [(&CStr, *const c_void); 8] = [
        (CLAP_EXT_THREAD_CHECK, &THREADS as *const _ as _),
        (CLAP_EXT_LATENCY, &LATE as *const _ as _),
        (CLAP_EXT_STATE, &STATE as *const _ as _),
        (CLAP_EXT_TAIL, &TAIL as *const _ as _),
        (CLAP_EXT_PARAMS, &PARAMS as *const _ as _),
        (CLAP_EXT_GUI, &GUI as *const _ as _),
        (CLAP_EXT_TRACK_INFO, &TRACK as *const _ as _),
        (CLAP_EXT_TRACK_INFO_COMPAT, &TRACK as *const _ as _),
    ];
    let copy = unsafe { Host::from(host) }.is_some_and(|host| host.copy);
    if id == COPY && copy {
        return &COPIED as *const _ as _;
    }
    offered
        .iter()
        .find(|(name, _)| *name == id)
        .map_or(std::ptr::null(), |(_, what)| *what)
}
