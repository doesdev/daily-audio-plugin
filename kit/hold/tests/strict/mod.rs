//! A plugin made by hand that holds its host to the rules: it writes
//! down the thread it was told it is on each time it is called, asks
//! to be called back, and counts what is made of it. None of ours
//! would notice a host that got these wrong.

use clap_sys::events::*;
use clap_sys::ext::audio_ports::*;
use clap_sys::ext::gui::*;
use clap_sys::ext::note_ports::*;
use clap_sys::ext::params::{CLAP_EXT_PARAMS, clap_host_params, clap_plugin_params};
use clap_sys::ext::tail::{CLAP_EXT_TAIL, clap_plugin_tail};
use clap_sys::ext::thread_check::{CLAP_EXT_THREAD_CHECK, clap_host_thread_check};
use clap_sys::ext::track_info::{
    CLAP_EXT_TRACK_INFO, clap_host_track_info, clap_plugin_track_info, clap_track_info,
};
use clap_sys::host::clap_host;
use clap_sys::plugin::{clap_plugin, clap_plugin_descriptor};
use clap_sys::process::{CLAP_PROCESS_CONTINUE, clap_process, clap_process_status};
use clap_sys::version::CLAP_VERSION;
use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// What it was told, kept by the test as well as by the plugin.
#[derive(Default)]
pub struct Seen {
    /// What was called, and whether that was said to be on the main
    /// thread and on the audio thread.
    pub calls: Mutex<Vec<(&'static str, bool, bool)>>,
    pub blocks: AtomicU32,
    pub blocks_told: AtomicU32,
    pub called_back: AtomicU32,
    pub destroyed: AtomicU32,
    /// The offsets of the settings in the last block, in the order given.
    pub offsets: Mutex<Vec<u32>>,
    /// Whether it says no when it is made ready.
    pub refuses: AtomicBool,
    /// Whether a person is turning setting 7 in its editor.
    pub turning: AtomicBool,
    /// The track it was last told it is on.
    pub track: Mutex<String>,
    pub tail: AtomicU32,
    /// The size its editor is, which is never under 300 by 200.
    pub size: Mutex<(u32, u32)>,
    /// Where its editor is, and how large things are there.
    pub window: Mutex<(usize, f64)>,
    pub kind: Mutex<Kind>,
    /// What it plays of its own in the next block.
    pub plays: Mutex<Vec<Note>>,
    /// Whether it says that it may.
    pub may_play: AtomicBool,
    /// The notes in the last block, as it was given them.
    pub notes: Mutex<Vec<Note>>,
}

/// What it says it is.
#[derive(Clone, Copy)]
pub struct Kind {
    /// Whether each of its inputs is the main one.
    pub ins: &'static [bool],
    /// How many channels each output after its first has.
    pub more: &'static [u32],
    pub instrument: bool,
    /// The ways it can be told notes, or none if it takes none.
    pub dialects: clap_note_dialect,
}

impl Default for Kind {
    fn default() -> Self {
        Self {
            ins: &[true],
            more: &[],
            instrument: false,
            dialects: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Note {
    /// Three bytes, and when.
    Midi([u8; 3], u32),
    /// Which kind of event, on which channel and key, how hard, and
    /// when.
    Own(u16, i16, i16, f64, u32),
}

thread_local! {
    /// What the host does the next time an editor here is put in a
    /// window, sized or let go of, from a message that is run as it is:
    /// a webview runs them while it is made.
    pub static MEANWHILE: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
}

// Does it, and writes down when what it was done under is over. The
// plugin is not looked at after: it may have been ended.
fn pump(this: &Strict, over: &'static str) {
    let seen = this.seen.clone();
    if let Some(does) = MEANWHILE.take() {
        does();
        seen.calls.lock().unwrap().push((over, true, false));
    }
}

struct Strict {
    raw: clap_plugin,
    host: *const clap_host,
    seen: Arc<Seen>,
}

const fn words(features: *const *const c_char) -> clap_plugin_descriptor {
    clap_plugin_descriptor {
        clap_version: CLAP_VERSION,
        id: c"test.strict".as_ptr(),
        name: c"Strict".as_ptr(),
        vendor: c"Nobody".as_ptr(),
        url: c"".as_ptr(),
        manual_url: c"".as_ptr(),
        support_url: c"".as_ptr(),
        version: c"1".as_ptr(),
        description: c"".as_ptr(),
        features,
    }
}

struct Features([*const c_char; 2]);
unsafe impl Sync for Features {}

static WORDS: clap_plugin_descriptor = words(std::ptr::null());
static PLAYED: Features = Features([c"instrument".as_ptr(), std::ptr::null()]);
static PLAYED_WORDS: clap_plugin_descriptor = words(PLAYED.0.as_ptr());

unsafe fn this<'a>(plugin: *const clap_plugin) -> &'a Strict {
    unsafe { &*((*plugin).plugin_data as *const Strict) }
}

unsafe fn host_has<'a, T>(host: *const clap_host, id: &CStr) -> &'a T {
    unsafe { &*((*host).get_extension.unwrap()(host, id.as_ptr()) as *const T) }
}

impl Strict {
    // What its editor did since it was last asked: took hold of a
    // setting, moved it and let go.
    fn tell(&self, to: *const clap_output_events) {
        if !self.seen.turning.swap(false, Ordering::Relaxed) {
            return;
        }
        let header = |size: usize, type_: u16| clap_event_header {
            size: size as u32,
            time: 0,
            space_id: CLAP_CORE_EVENT_SPACE_ID,
            type_,
            flags: 0,
        };
        let gesture = |kind| clap_event_param_gesture {
            header: header(size_of::<clap_event_param_gesture>(), kind),
            param_id: 7,
        };
        let value = clap_event_param_value {
            header: header(size_of::<clap_event_param_value>(), CLAP_EVENT_PARAM_VALUE),
            param_id: 7,
            cookie: std::ptr::null_mut(),
            note_id: -1,
            port_index: -1,
            channel: -1,
            key: -1,
            value: 0.75,
        };
        let push = unsafe { (*to).try_push.unwrap() };
        let (begin, end) = (
            gesture(CLAP_EVENT_PARAM_GESTURE_BEGIN),
            gesture(CLAP_EVENT_PARAM_GESTURE_END),
        );
        for head in [&begin.header, &value.header, &end.header] {
            assert!(unsafe { push(to, head) });
        }
    }

    fn play(&self, to: *const clap_output_events) {
        let header = |size: usize, type_: u16, time: u32| clap_event_header {
            size: size as u32,
            time,
            space_id: CLAP_CORE_EVENT_SPACE_ID,
            type_,
            flags: 0,
        };
        let push = unsafe { (*to).try_push.unwrap() };
        for one in self.seen.plays.lock().unwrap().drain(..) {
            let pushed = match one {
                Note::Midi(data, at) => {
                    let event = clap_event_midi {
                        header: header(size_of::<clap_event_midi>(), CLAP_EVENT_MIDI, at),
                        port_index: 0,
                        data,
                    };
                    unsafe { push(to, &event.header) }
                }
                Note::Own(kind, channel, key, velocity, at) => {
                    let event = clap_event_note {
                        header: header(size_of::<clap_event_note>(), kind, at),
                        note_id: -1,
                        port_index: 0,
                        channel,
                        key,
                        velocity,
                    };
                    unsafe { push(to, &event.header) }
                }
            };
            assert!(pushed);
        }
    }

    // Not for the audio thread's own calls: it takes a lock and grows.
    fn note(&self, what: &'static str) {
        let (main, audio) = self.told();
        self.seen.calls.lock().unwrap().push((what, main, audio));
    }

    fn told(&self) -> (bool, bool) {
        let host = unsafe { &*self.host };
        let ext = unsafe {
            host.get_extension.unwrap()(self.host, CLAP_EXT_THREAD_CHECK.as_ptr())
                as *const clap_host_thread_check
        };
        let ext = unsafe { ext.as_ref() }.expect("a host that says which thread this is");
        unsafe {
            (
                ext.is_main_thread.unwrap()(self.host),
                ext.is_audio_thread.unwrap()(self.host),
            )
        }
    }
}

unsafe extern "C" fn init(plugin: *const clap_plugin) -> bool {
    let this = unsafe { this(plugin) };
    this.note("init");
    unsafe { (*this.host).request_callback.unwrap()(this.host) };
    !this.seen.refuses.load(Ordering::Relaxed)
}

unsafe extern "C" fn destroy(plugin: *const clap_plugin) {
    let this = unsafe { Box::from_raw((*plugin).plugin_data as *mut Strict) };
    this.note("destroy");
    this.seen.destroyed.fetch_add(1, Ordering::Relaxed);
}

unsafe extern "C" fn activate(plugin: *const clap_plugin, _: f64, _: u32, _: u32) -> bool {
    unsafe { this(plugin) }.note("activate");
    true
}

unsafe extern "C" fn deactivate(plugin: *const clap_plugin) {
    unsafe { this(plugin) }.note("deactivate");
}

unsafe extern "C" fn start(plugin: *const clap_plugin) -> bool {
    unsafe { this(plugin) }.note("start");
    true
}

unsafe extern "C" fn stop(plugin: *const clap_plugin) {
    unsafe { this(plugin) }.note("stop");
}

unsafe extern "C" fn reset(plugin: *const clap_plugin) {
    unsafe { this(plugin) }.note("reset");
}

// Says nothing of its output, which the host must then have cleared.
unsafe extern "C" fn process(
    plugin: *const clap_plugin,
    process: *const clap_process,
) -> clap_process_status {
    let this = unsafe { this(plugin) };
    this.seen.blocks.fetch_add(1, Ordering::Relaxed);
    if this.told() == (false, true) {
        this.seen.blocks_told.fetch_add(1, Ordering::Relaxed);
    }
    let process = unsafe { &*process };
    let events = unsafe { &*process.in_events };
    let mut offsets = this.seen.offsets.lock().unwrap();
    let mut notes = this.seen.notes.lock().unwrap();
    offsets.clear();
    notes.clear();
    for i in 0..unsafe { events.size.unwrap()(events) } {
        let head: &clap_event_header = unsafe { &*events.get.unwrap()(events, i) };
        if head.space_id == CLAP_CORE_EVENT_SPACE_ID && head.type_ == CLAP_EVENT_PARAM_VALUE {
            offsets.push(head.time);
        }
        match (head.space_id, head.type_) {
            (CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_MIDI) => {
                let e = unsafe { &*(head as *const _ as *const clap_event_midi) };
                notes.push(Note::Midi(e.data, head.time));
            }
            (CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_NOTE_ON | CLAP_EVENT_NOTE_OFF) => {
                let e = unsafe { &*(head as *const _ as *const clap_event_note) };
                assert_eq!((e.port_index, e.note_id), (0, -1));
                let one = Note::Own(head.type_, e.channel, e.key, e.velocity, head.time);
                notes.push(one);
            }
            _ => {}
        }
    }
    let many = this.seen.kind.lock().unwrap().ins.len();
    assert_eq!(process.audio_inputs_count as usize, many, "as it said");
    assert_eq!(process.audio_inputs.is_null(), many == 0);
    let more = this.seen.kind.lock().unwrap().more;
    assert_eq!(process.audio_outputs_count as usize, 1 + more.len());
    for (k, many) in more.iter().enumerate() {
        let out = unsafe { &*process.audio_outputs.add(k + 1) };
        assert_eq!(out.channel_count, *many);
        for ch in 0..*many as usize {
            let at = unsafe { *out.data32.add(ch) };
            let sound =
                unsafe { std::slice::from_raw_parts_mut(at, process.frames_count as usize) };
            sound.fill(k as f32 + 1.0);
        }
    }
    this.tell(process.out_events);
    this.play(process.out_events);
    CLAP_PROCESS_CONTINUE
}

unsafe extern "C" fn on_main_thread(plugin: *const clap_plugin) {
    let this = unsafe { this(plugin) };
    this.note("on_main_thread");
    this.seen.called_back.fetch_add(1, Ordering::Relaxed);
}

static PORTS: clap_plugin_audio_ports = clap_plugin_audio_ports {
    count: Some(port_count),
    get: Some(port_get),
};

unsafe extern "C" fn port_count(plugin: *const clap_plugin, is_input: bool) -> u32 {
    match is_input {
        true => unsafe { this(plugin) }.seen.kind.lock().unwrap().ins.len() as u32,
        false => 1 + unsafe { this(plugin) }.seen.kind.lock().unwrap().more.len() as u32,
    }
}

unsafe extern "C" fn port_get(
    plugin: *const clap_plugin,
    index: u32,
    is_input: bool,
    info: *mut clap_audio_port_info,
) -> bool {
    let kind = *unsafe { this(plugin) }.seen.kind.lock().unwrap();
    let at = index as usize;
    let more = at.checked_sub(1).and_then(|k| kind.more.get(k));
    let port = match is_input {
        true => kind.ins.get(at).map(|main| (*main, 2)),
        false if at == 0 => Some((true, 2)),
        false => more.map(|many| (false, *many)),
    };
    let Some((main, many)) = port else {
        return false;
    };
    let info = unsafe { &mut *info };
    info.id = index;
    let name = format!("Port {index}");
    let bytes = name.bytes().chain([0]).zip(&mut info.name);
    bytes.for_each(|(from, to)| *to = from as c_char);
    info.flags = if main { CLAP_AUDIO_PORT_IS_MAIN } else { 0 };
    info.channel_count = many;
    info.port_type = CLAP_PORT_STEREO.as_ptr();
    true
}

static NOTES: clap_plugin_note_ports = clap_plugin_note_ports {
    count: Some(note_count),
    get: Some(note_get),
};

unsafe extern "C" fn note_count(plugin: *const clap_plugin, is_input: bool) -> u32 {
    let seen = &unsafe { this(plugin) }.seen;
    match is_input {
        true => u32::from(seen.kind.lock().unwrap().dialects != 0),
        false => u32::from(seen.may_play.load(Ordering::Relaxed)),
    }
}

unsafe extern "C" fn note_get(
    plugin: *const clap_plugin,
    index: u32,
    _: bool,
    info: *mut clap_note_port_info,
) -> bool {
    let info = unsafe { &mut *info };
    info.id = 0;
    info.supported_dialects = unsafe { this(plugin) }.seen.kind.lock().unwrap().dialects;
    info.preferred_dialect = CLAP_NOTE_DIALECT_CLAP;
    index == 0
}

static PARAMS: clap_plugin_params = clap_plugin_params {
    count: None,
    get_info: None,
    get_value: None,
    value_to_text: None,
    text_to_value: None,
    flush: Some(flush),
};

unsafe extern "C" fn flush(
    plugin: *const clap_plugin,
    _: *const clap_input_events,
    to: *const clap_output_events,
) {
    unsafe { this(plugin) }.tell(to);
}

static TRACK: clap_plugin_track_info = clap_plugin_track_info {
    changed: Some(track_changed),
};

unsafe extern "C" fn track_changed(plugin: *const clap_plugin) {
    let this = unsafe { this(plugin) };
    let ext: &clap_host_track_info = unsafe { host_has(this.host, CLAP_EXT_TRACK_INFO) };
    let mut info: clap_track_info = unsafe { std::mem::zeroed() };
    if unsafe { ext.get.unwrap()(this.host, &mut info) } {
        let name = unsafe { CStr::from_ptr(info.name.as_ptr()) };
        *this.seen.track.lock().unwrap() = name.to_str().unwrap().to_string();
    }
}

static TAIL: clap_plugin_tail = clap_plugin_tail { get: Some(tail) };

unsafe extern "C" fn tail(plugin: *const clap_plugin) -> u32 {
    unsafe { this(plugin) }.seen.tail.load(Ordering::Relaxed)
}

static GUI: clap_plugin_gui = clap_plugin_gui {
    is_api_supported: Some(can_show),
    get_preferred_api: None,
    create: Some(gui_create),
    destroy: Some(gui_destroy),
    set_scale: Some(gui_scale),
    get_size: Some(gui_size),
    can_resize: Some(gui_can_resize),
    get_resize_hints: None,
    adjust_size: Some(gui_adjust),
    set_size: Some(gui_resize),
    set_parent: Some(gui_parent),
    set_transient: None,
    suggest_title: None,
    show: Some(gui_show),
    hide: Some(gui_hide),
};

unsafe extern "C" fn can_show(_: *const clap_plugin, _: *const c_char, floats: bool) -> bool {
    !floats
}

unsafe extern "C" fn gui_create(p: *const clap_plugin, _: *const c_char, _: bool) -> bool {
    let this = unsafe { this(p) };
    this.note("gui.create");
    *this.seen.size.lock().unwrap() = (600, 400);
    true
}

unsafe extern "C" fn gui_destroy(p: *const clap_plugin) {
    let this = unsafe { this(p) };
    this.note("gui.destroy");
    pump(this, "gui.destroy is over");
}

unsafe extern "C" fn gui_scale(p: *const clap_plugin, scale: f64) -> bool {
    unsafe { this(p) }.seen.window.lock().unwrap().1 = scale;
    true
}

unsafe extern "C" fn gui_size(p: *const clap_plugin, w: *mut u32, h: *mut u32) -> bool {
    unsafe { (*w, *h) = *this(p).seen.size.lock().unwrap() };
    true
}

unsafe extern "C" fn gui_can_resize(_: *const clap_plugin) -> bool {
    true
}

unsafe extern "C" fn gui_adjust(_: *const clap_plugin, w: *mut u32, h: *mut u32) -> bool {
    unsafe { (*w, *h) = ((*w).max(300), (*h).max(200)) };
    true
}

unsafe extern "C" fn gui_resize(p: *const clap_plugin, w: u32, h: u32) -> bool {
    let this = unsafe { this(p) };
    *this.seen.size.lock().unwrap() = (w, h);
    pump(this, "gui.set_size is over");
    true
}

unsafe extern "C" fn gui_parent(p: *const clap_plugin, window: *const clap_window) -> bool {
    let this = unsafe { this(p) };
    this.note("gui.set_parent");
    this.seen.window.lock().unwrap().0 = unsafe { (*window).specific.ptr } as usize;
    pump(this, "gui.set_parent is over");
    true
}

unsafe extern "C" fn gui_show(p: *const clap_plugin) -> bool {
    unsafe { this(p) }.note("gui.show");
    true
}

unsafe extern "C" fn gui_hide(p: *const clap_plugin) -> bool {
    unsafe { this(p) }.note("gui.hide");
    true
}

/// Has the editor of the plugin behind `host` ask to be another size.
pub fn asks_for_size(host: *const clap_host, w: u32, h: u32) -> bool {
    let ext: &clap_host_gui = unsafe { host_has(host, CLAP_EXT_GUI) };
    unsafe { ext.request_resize.unwrap()(host, w, h) }
}

/// Has it say that its editor has gone.
pub fn says_it_shut(host: *const clap_host) {
    let ext: &clap_host_gui = unsafe { host_has(host, CLAP_EXT_GUI) };
    unsafe { ext.closed.unwrap()(host, true) };
}

unsafe extern "C" fn extension(_: *const clap_plugin, id: *const c_char) -> *const c_void {
    let id = unsafe { CStr::from_ptr(id) };
    let all: [(&CStr, *const c_void); 6] = [
        (CLAP_EXT_AUDIO_PORTS, &PORTS as *const _ as _),
        (CLAP_EXT_NOTE_PORTS, &NOTES as *const _ as _),
        (CLAP_EXT_GUI, &GUI as *const _ as _),
        (CLAP_EXT_PARAMS, &PARAMS as *const _ as _),
        (CLAP_EXT_TRACK_INFO, &TRACK as *const _ as _),
        (CLAP_EXT_TAIL, &TAIL as *const _ as _),
    ];
    let found = all.iter().find(|(name, _)| *name == id);
    found.map_or(std::ptr::null(), |(_, what)| *what)
}

/// Has the plugin behind `host` ask for its editor's moves to be heard.
pub fn asks_to_be_heard(host: *const clap_host) {
    let ext: &clap_host_params = unsafe { host_has(host, CLAP_EXT_PARAMS) };
    unsafe { ext.request_flush.unwrap()(host) };
}

/// What a file says it is.
pub fn described(kind: &Kind) -> *const clap_plugin_descriptor {
    match kind.instrument {
        true => &PLAYED_WORDS,
        false => &WORDS,
    }
}

/// One of these for `host`, telling `seen`.
pub fn make(host: *const clap_host, seen: &Arc<Seen>) -> *const clap_plugin {
    let desc = described(&seen.kind.lock().unwrap());
    let strict = Box::into_raw(Box::new(Strict {
        raw: clap_plugin {
            desc,
            plugin_data: std::ptr::null_mut(),
            init: Some(init),
            destroy: Some(destroy),
            activate: Some(activate),
            deactivate: Some(deactivate),
            start_processing: Some(start),
            stop_processing: Some(stop),
            reset: Some(reset),
            process: Some(process),
            get_extension: Some(extension),
            on_main_thread: Some(on_main_thread),
        },
        host,
        seen: seen.clone(),
    }));
    unsafe {
        (*strict).raw.plugin_data = strict as *mut c_void;
        &(*strict).raw
    }
}
