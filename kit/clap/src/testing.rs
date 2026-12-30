//! A host for tests: makes a plugin the way a CLAP host does and plays
//! it a block at a time. Everything a block needs is made up front, so
//! `block` itself never allocates and an allocation counted across it
//! is the plugin's.

use crate::instance::Core;
use crate::place::{PLACE, Placed, Step};
use crate::{Descriptor, create};
use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::color::clap_color;
use clap_sys::events::*;
use clap_sys::ext::audio_ports::*;
use clap_sys::ext::latency::{CLAP_EXT_LATENCY, clap_plugin_latency};
use clap_sys::ext::params::{CLAP_EXT_PARAMS, clap_param_info, clap_plugin_params};
use clap_sys::ext::state::{CLAP_EXT_STATE, clap_plugin_state};
use clap_sys::ext::state_context::{CLAP_EXT_STATE_CONTEXT, clap_plugin_state_context};
use clap_sys::ext::track_info::*;
use clap_sys::host::clap_host;
use clap_sys::plugin::clap_plugin;
use clap_sys::process::{CLAP_PROCESS_ERROR, clap_process};
use clap_sys::stream::{clap_istream, clap_ostream};
use clap_sys::version::CLAP_VERSION;
use kit::{Event, Plugin, Spec};
use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// An event the host hands in: each starts with its header.
#[derive(Clone, Copy)]
enum In {
    Value(clap_event_param_value),
    Midi(clap_event_midi),
    Note(clap_event_note),
    Expression(clap_event_note_expression),
}

/// Something the plugin sent out of a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Out {
    Midi(u32, [u8; 3]),
    Begin(u32),
    /// A setting's host id and its plain value.
    Value(u32, f64),
    End(u32),
}

struct Lists {
    input: Vec<In>,
    output: Vec<Out>,
}

unsafe extern "C" fn in_size(list: *const clap_input_events) -> u32 {
    let lists = unsafe { &*((*list).ctx as *const Lists) };
    lists.input.len() as u32
}

unsafe extern "C" fn in_get(
    list: *const clap_input_events,
    index: u32,
) -> *const clap_event_header {
    let lists = unsafe { &*((*list).ctx as *const Lists) };
    match lists.input.get(index as usize) {
        Some(In::Value(e)) => &e.header,
        Some(In::Midi(e)) => &e.header,
        Some(In::Note(e)) => &e.header,
        Some(In::Expression(e)) => &e.header,
        None => std::ptr::null(),
    }
}

unsafe extern "C" fn out_push(
    list: *const clap_output_events,
    event: *const clap_event_header,
) -> bool {
    let lists = unsafe { &mut *((*list).ctx as *mut Lists) };
    let Some(head) = (unsafe { event.as_ref() }) else {
        return false;
    };
    if lists.output.len() == lists.output.capacity() {
        return false;
    }

    let gesture = || unsafe { &*(event as *const clap_event_param_gesture) }.param_id;
    let seen = match head.type_ {
        CLAP_EVENT_MIDI => {
            let m = unsafe { &*(event as *const clap_event_midi) };
            Out::Midi(head.time, m.data)
        }
        CLAP_EVENT_PARAM_VALUE => {
            let v = unsafe { &*(event as *const clap_event_param_value) };
            Out::Value(v.param_id, v.value)
        }
        CLAP_EVENT_PARAM_GESTURE_BEGIN => Out::Begin(gesture()),
        CLAP_EVENT_PARAM_GESTURE_END => Out::End(gesture()),
        _ => return true,
    };
    lists.output.push(seen);
    true
}

unsafe extern "C" fn no_extension(_: *const clap_host, _: *const c_char) -> *const c_void {
    std::ptr::null()
}

unsafe extern "C" fn nothing(_: *const clap_host) {}

// What a `Host` keeps for its plugin to reach through `host_data`: the
// track's name, and how often it has been asked to start the plugin
// again.
#[derive(Default)]
struct Told {
    track: RefCell<String>,
    // Both may be asked for from any thread.
    restarts: AtomicU32,
    called: AtomicBool,
}

unsafe extern "C" fn restart_asked(host: *const clap_host) {
    if let Some(told) = unsafe { ((*host).host_data as *const Told).as_ref() } {
        told.restarts.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe extern "C" fn callback_asked(host: *const clap_host) {
    if let Some(told) = unsafe { ((*host).host_data as *const Told).as_ref() } {
        told.called.store(true, Ordering::Release);
    }
}

/// The colour it has every track in.
const TRACK_COLOUR: clap_color = clap_color {
    alpha: 255,
    red: 0xE0,
    green: 0x40,
    blue: 0x7F,
};

// A host that names the plugin's track: `host_data` is the name.
static TRACKS: clap_host_track_info = clap_host_track_info {
    get: Some(track_of),
};

unsafe extern "C" fn track_of(host: *const clap_host, info: *mut clap_track_info) -> bool {
    let name = unsafe { ((*host).host_data as *const Told).as_ref() }.map(|told| &told.track);
    let (Some(name), Some(info)) = (name, unsafe { info.as_mut() }) else {
        return false;
    };
    let name = name.borrow();
    if name.is_empty() {
        return false;
    }
    info.flags = CLAP_TRACK_INFO_HAS_TRACK_NAME | CLAP_TRACK_INFO_HAS_TRACK_COLOR;
    info.color = TRACK_COLOUR;
    let room = info.name.len() - 1;
    for (slot, byte) in info.name.iter_mut().zip(name.bytes().take(room)) {
        *slot = byte as c_char;
    }
    info.name[name.len().min(room)] = 0;
    true
}

unsafe extern "C" fn names_tracks(_: *const clap_host, id: *const c_char) -> *const c_void {
    match unsafe { CStr::from_ptr(id) } == CLAP_EXT_TRACK_INFO {
        true => &TRACKS as *const _ as *const c_void,
        false => std::ptr::null(),
    }
}

/// How a host's stream behaves, since hosts differ: how much it
/// gives or takes in one call, and whether a read at the end is
/// called a failure where the rules say it gives nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Manner {
    pub at_a_time: usize,
    pub fails_at_the_end: bool,
}

impl Manner {
    /// Everything asked for at once, and the end as the rules have it.
    pub const PLAIN: Self = Self {
        at_a_time: usize::MAX,
        fails_at_the_end: false,
    };
}

type Held = (Vec<u8>, usize, Manner);

unsafe extern "C" fn write(stream: *const clap_ostream, buffer: *const c_void, size: u64) -> i64 {
    let (bytes, _, manner) = unsafe { &mut *((*stream).ctx as *mut Held) };
    let take = (size as usize).min(manner.at_a_time);
    bytes.extend_from_slice(unsafe { std::slice::from_raw_parts(buffer.cast(), take) });
    take as i64
}

unsafe extern "C" fn read(stream: *const clap_istream, buffer: *mut c_void, size: u64) -> i64 {
    let (bytes, at, manner) = unsafe { &mut *((*stream).ctx as *mut Held) };
    let take = (size as usize).min(manner.at_a_time).min(bytes.len() - *at);
    unsafe { std::ptr::copy_nonoverlapping(bytes[*at..].as_ptr(), buffer.cast(), take) };
    *at += take;
    match take == 0 && manner.fails_at_the_end {
        true => -1,
        false => take as i64,
    }
}

/// A host that offers nothing, for a plugin made outside `Host`.
pub fn no_host() -> clap_host {
    kit::send::alone();
    clap_host {
        clap_version: CLAP_VERSION,
        host_data: std::ptr::null_mut(),
        name: c"kit test host".as_ptr(),
        vendor: c"kit".as_ptr(),
        url: c"".as_ptr(),
        version: c"0".as_ptr(),
        get_extension: Some(no_extension),
        request_restart: Some(nothing),
        request_process: Some(nothing),
        request_callback: Some(nothing),
    }
}

fn header<T>(time: u32, kind: u16) -> clap_event_header {
    clap_event_header {
        size: size_of::<T>() as u32,
        time,
        space_id: CLAP_CORE_EVENT_SPACE_ID,
        type_: kind,
        flags: 0,
    }
}

/// A plugin made through `create` and activated.
pub struct Host {
    pub spec: Spec,
    plugin: *const clap_plugin,
    // Never resized: the pointers below are into them.
    input: Vec<Vec<f32>>,
    output: Vec<Vec<f32>>,
    in_ptrs: Vec<*mut f32>,
    out_ptrs: Vec<*mut f32>,
    key: Vec<Vec<f32>>,
    key_ptrs: Vec<*mut f32>,
    lists: Box<Lists>,
    // Kept alive: the plugin holds pointers to both.
    _host: Box<clap_host>,
    // The track the host says the plugin is on.
    told: Box<Told>,
    _desc: Box<Descriptor>,
    rate: f32,
    promised: usize,
    rendering: bool,
    // Started, and processing.
    active: bool,
    going: bool,
}

impl Host {
    /// Makes plugin `P` at `rate`, promised blocks of at most `block`.
    pub fn load<P: Plugin>(rate: f32, block: usize) -> Self {
        Self::load_in::<P>(c"kit test host", rate, block)
    }

    /// The same in a host that goes by `name`.
    pub fn load_in<P: Plugin>(name: &'static CStr, rate: f32, block: usize) -> Self {
        Self::load_as::<P>(name, rate, block, block)
    }

    /// Makes plugin `P` promised blocks of at most `promised`, with
    /// room to hand it up to `block` all the same.
    pub fn load_promised<P: Plugin>(rate: f32, promised: usize, block: usize) -> Self {
        Self::load_as::<P>(c"kit test host", rate, promised, block)
    }

    fn load_as<P: Plugin>(name: &'static CStr, rate: f32, promised: usize, block: usize) -> Self {
        let mut host = Self::make::<P>(name, rate, promised, block);
        host.activate(true);
        host.process(true);
        host
    }

    /// Makes plugin `P` and asks nothing more of it: `ask` does the
    /// rest.
    pub fn made<P: Plugin>() -> Self {
        Self::make::<P>(c"kit test host", 48_000.0, 0, 0)
    }

    fn make<P: Plugin>(name: &'static CStr, rate: f32, promised: usize, block: usize) -> Self {
        kit::send::alone();
        let spec = Spec::of::<P>();
        let desc = Box::new(Descriptor::of::<P>());
        let told = Box::new(Told::default());
        let host = Box::new(clap_host {
            host_data: &*told as *const Told as *mut c_void,
            get_extension: Some(names_tracks),
            request_restart: Some(restart_asked),
            request_callback: Some(callback_asked),
            name: name.as_ptr(),
            ..no_host()
        });
        let plugin = create::<P>(desc.raw(), &*host);
        let raw = unsafe { plugin.as_ref() }.expect("a plugin");
        assert!(unsafe { raw.init.expect("init")(plugin) });

        let buffers = |n: u32| -> Vec<Vec<f32>> { (0..n).map(|_| vec![0.0; block]).collect() };
        let mut input = buffers(spec.info.audio_in);
        let mut output = buffers(spec.info.audio_out);
        let mut key = buffers(spec.key_in * spec.keys);
        Self {
            key_ptrs: key.iter_mut().map(|b| b.as_mut_ptr()).collect(),
            key,
            spec,
            plugin,
            in_ptrs: input.iter_mut().map(|b| b.as_mut_ptr()).collect(),
            out_ptrs: output.iter_mut().map(|b| b.as_mut_ptr()).collect(),
            input,
            output,
            lists: Box::new(Lists {
                input: Vec::with_capacity(kit::EVENTS),
                output: Vec::with_capacity(kit::EVENTS),
            }),
            _host: host,
            told,
            _desc: desc,
            rate,
            promised,
            rendering: false,
            active: false,
            going: false,
        }
    }

    fn raw(&self) -> &clap_plugin {
        unsafe { &*self.plugin }
    }

    /// What the instance shares with its editor.
    pub fn scope(&self) -> Arc<kit::Scope> {
        unsafe { Core::from(self.plugin) }
            .expect("an instance")
            .shared
            .scope()
    }

    /// As a host does before it renders to a file, or goes back to
    /// playing: stops, says which, and starts again.
    pub fn offline(&mut self, on: bool) {
        self.process(false);
        self.activate(false);
        self.renders(on);
        self.activate(true);
        self.process(true);
    }

    fn activate(&mut self, on: bool) {
        if std::mem::replace(&mut self.active, on) == on {
            return;
        }
        let raw = self.raw();
        match on {
            true => assert!(unsafe {
                raw.activate.expect("activate")(
                    self.plugin,
                    self.rate as f64,
                    1,
                    self.promised as u32,
                )
            }),
            false => unsafe { raw.deactivate.expect("deactivate")(self.plugin) },
        }
    }

    fn process(&mut self, on: bool) {
        if std::mem::replace(&mut self.going, on) == on {
            return;
        }
        let raw = self.raw();
        match on {
            true => assert!(unsafe { raw.start_processing.expect("start")(self.plugin) }),
            false => unsafe { raw.stop_processing.expect("stop")(self.plugin) },
        }
    }

    /// Asks what a host was once written down as asking, here of this
    /// plugin (`kit::Record`). What a VST3's host says otherwise is
    /// said as the format has it. Blocks, saving and loading are for
    /// whoever has the sound and the bytes.
    pub fn ask(&mut self, called: &kit::Called) {
        let [a, b, c, _] = called.numbers;
        let on = a != 0.0;
        match called.call {
            kit::Call::Setup => {
                self.process(false);
                self.activate(false);
                self.has_room(b as usize);
                (self.rate, self.promised) = (a as f32, b as usize);
                // Two is what a VST3 calls rendering.
                if (c == 2.0) != self.rendering {
                    self.renders(c == 2.0);
                }
                self.activate(true);
            }
            kit::Call::Active => {
                if !on {
                    self.process(false);
                }
                self.activate(on);
            }
            kit::Call::Processing => self.process(on),
            kit::Call::Reset if self.active => unsafe {
                self.raw().reset.expect("reset")(self.plugin)
            },
            kit::Call::Render => self.renders(on),
            kit::Call::Flush if self.going => self.block(0),
            kit::Call::Latency => _ = self.latency(),
            _ => {}
        }
    }

    // Off the audio thread: blocks as long as this can be handed over.
    fn has_room(&mut self, block: usize) {
        for (bufs, ptrs) in [
            (&mut self.input, &mut self.in_ptrs),
            (&mut self.output, &mut self.out_ptrs),
            (&mut self.key, &mut self.key_ptrs),
        ] {
            for (buf, ptr) in bufs.iter_mut().zip(ptrs) {
                buf.resize(block.max(buf.len()), 0.0);
                *ptr = buf.as_mut_ptr();
            }
        }
    }

    /// As the editor does with a control that is moved: what the page
    /// says, for the host to be told of when it next asks.
    pub fn edit(&self, id: u32, norm: f64) {
        let core = unsafe { Core::from(self.plugin) }.expect("an instance");
        let index = self.spec.index_of(id).expect("an id");
        core.shared.set(index, norm);
        core.shared.edit(index, kit::SET);
    }

    fn renders(&mut self, on: bool) {
        self.rendering = on;
        let render = self.extension::<clap_sys::ext::render::clap_plugin_render>(
            clap_sys::ext::render::CLAP_EXT_RENDER,
        );
        let mode = match on {
            true => clap_sys::ext::render::CLAP_RENDER_OFFLINE,
            false => clap_sys::ext::render::CLAP_RENDER_REALTIME,
        };
        let set = render.set.expect("set");
        assert!(unsafe { set(self.plugin, mode) });
    }

    /// As a host does when the plugin's track is named or renamed.
    pub fn name_track(&self, name: &str) {
        *self.told.track.borrow_mut() = name.to_string();
        let ext = self.extension::<clap_plugin_track_info>(CLAP_EXT_TRACK_INFO);
        unsafe { ext.changed.expect("changed")(self.plugin) };
    }

    fn extension<T>(&self, id: &CStr) -> &T {
        let get = self.raw().get_extension.expect("get_extension");
        let ext = unsafe { get(self.plugin, id.as_ptr()) } as *const T;
        unsafe { ext.as_ref() }.expect("the extension")
    }

    /// Opens the editor in a hidden window, drags it to `drag` and
    /// shuts it: the size it asked to be opened at.
    #[cfg(windows)]
    pub fn open_window(&self, drag: Option<(u32, u32)>) -> (u32, u32) {
        use clap_sys::ext::gui::*;
        let gui = self.extension::<clap_plugin_gui>(CLAP_EXT_GUI);
        let window = kit_webui::testing::HostWindow::open();
        let parent = clap_window {
            api: CLAP_WINDOW_API_WIN32.as_ptr(),
            specific: clap_window_handle {
                win32: window.hwnd(),
            },
        };
        let (mut w, mut h) = (0, 0);
        unsafe {
            assert!(gui.create.unwrap()(self.plugin, parent.api, false));
            assert!(gui.get_size.unwrap()(self.plugin, &mut w, &mut h));
            assert!(gui.set_parent.unwrap()(self.plugin, &parent));
            if let Some((w, h)) = drag {
                assert!(gui.set_size.unwrap()(self.plugin, w, h));
            }
            gui.destroy.unwrap()(self.plugin);
        }
        (w, h)
    }

    /// Input channel `ch` for the next block.
    pub fn input(&mut self, ch: usize) -> &mut [f32] {
        &mut self.input[ch]
    }

    /// Sidechain channel `ch` for the next block.
    pub fn key(&mut self, ch: usize) -> &mut [f32] {
        &mut self.key[ch]
    }

    /// Output channel `ch` of the last block.
    pub fn output(&self, ch: usize) -> &[f32] {
        &self.output[ch]
    }

    /// Automates the setting a host knows as `id` in the next block.
    pub fn set(&mut self, id: u32, norm: f64) {
        let Some(p) = self.spec.by_id(id) else {
            return;
        };
        self.lists.input.push(In::Value(clap_event_param_value {
            header: header::<clap_event_param_value>(0, CLAP_EVENT_PARAM_VALUE),
            param_id: id,
            cookie: std::ptr::null_mut(),
            note_id: -1,
            port_index: -1,
            channel: -1,
            key: -1,
            value: p.plain(norm),
        }));
    }

    /// A note or controller for the next block.
    pub fn send(&mut self, midi: Event) {
        self.lists.input.push(In::Midi(clap_event_midi {
            header: header::<clap_event_midi>(midi.offset, CLAP_EVENT_MIDI),
            port_index: 0,
            data: midi.data,
        }));
    }

    /// The same in the format's own words, as a host sends notes and
    /// pressure on them that does not send MIDI.
    pub fn send_in_words(&mut self, midi: Event) {
        let [status, key, much] = midi.data;
        let (channel, key) = (i16::from(status & 0x0F), i16::from(key));
        let much = f64::from(much) / 127.0;
        let note = |kind| {
            In::Note(clap_event_note {
                header: header::<clap_event_note>(midi.offset, kind),
                note_id: -1,
                port_index: 0,
                channel,
                key,
                velocity: much,
            })
        };
        self.lists.input.push(match status & 0xF0 {
            0x90 => note(CLAP_EVENT_NOTE_ON),
            0x80 => note(CLAP_EVENT_NOTE_OFF),
            _ => In::Expression(clap_event_note_expression {
                header: header::<clap_event_note_expression>(
                    midi.offset,
                    CLAP_EVENT_NOTE_EXPRESSION,
                ),
                expression_id: CLAP_NOTE_EXPRESSION_PRESSURE,
                note_id: -1,
                port_index: 0,
                channel,
                key,
                value: much,
            }),
        });
    }

    /// Plays `frames` of `input` into `output`. No allocation.
    pub fn block(&mut self, frames: usize) {
        self.lists.output.clear();
        let ctx = &mut *self.lists as *mut Lists as *mut c_void;
        let in_events = clap_input_events {
            ctx,
            size: Some(in_size),
            get: Some(in_get),
        };
        let out_events = clap_output_events {
            ctx,
            try_push: Some(out_push),
        };
        let buffer = |ptrs: &mut [*mut f32]| clap_audio_buffer {
            data32: ptrs.as_mut_ptr(),
            data64: std::ptr::null_mut(),
            channel_count: ptrs.len() as u32,
            latency: 0,
            constant_mask: 0,
        };
        // The input, then each sidechain the plugin has.
        let width = (self.spec.key_in as usize).max(1);
        let mut audio_in = vec![buffer(&mut self.in_ptrs)];
        audio_in.extend(self.key_ptrs.chunks_mut(width).map(buffer));
        let given = u32::from(!self.in_ptrs.is_empty()) + audio_in.len() as u32 - 1;
        let mut audio_out = buffer(&mut self.out_ptrs);
        let process = clap_process {
            steady_time: -1,
            frames_count: frames as u32,
            transport: std::ptr::null(),
            audio_inputs: audio_in.as_ptr(),
            audio_outputs: &mut audio_out,
            audio_inputs_count: given,
            audio_outputs_count: 1,
            in_events: &in_events,
            out_events: &out_events,
        };
        let run = self.raw().process.expect("process");
        assert_ne!(unsafe { run(self.plugin, &process) }, CLAP_PROCESS_ERROR);
        self.lists.input.clear();
    }

    /// As a host working in doubles does: every port must have said
    /// it takes them, and then all of `input` is played in blocks of
    /// `block`, in doubles. Allocates.
    pub fn render_fine(
        &mut self,
        input: &[Vec<f64>],
        frames: usize,
        block: usize,
    ) -> Vec<Vec<f64>> {
        use clap_sys::ext::audio_ports::*;
        let ports = unsafe {
            let get = self.raw().get_extension.expect("extensions");
            &*(get(self.plugin, CLAP_EXT_AUDIO_PORTS.as_ptr()) as *const clap_plugin_audio_ports)
        };
        for is_input in [true, false] {
            let count = unsafe { ports.count.expect("count")(self.plugin, is_input) };
            for index in 0..count {
                let mut info: clap_audio_port_info = unsafe { std::mem::zeroed() };
                assert!(unsafe {
                    ports.get.expect("get")(self.plugin, index, is_input, &mut info)
                });
                let fine =
                    CLAP_AUDIO_PORT_SUPPORTS_64BITS | CLAP_AUDIO_PORT_REQUIRES_COMMON_SAMPLE_SIZE;
                assert_eq!(info.flags & fine, fine, "a port that does not take doubles");
            }
        }
        let room = |n: usize| -> Vec<Vec<f64>> { (0..n).map(|_| vec![0.0; block]).collect() };
        let (mut ins, mut keys, mut outs) = (
            room(self.input.len()),
            room(self.key.len()),
            room(self.output.len()),
        );
        let ptrs = |bufs: &mut Vec<Vec<f64>>| -> Vec<*mut f64> {
            bufs.iter_mut().map(|b| b.as_mut_ptr()).collect()
        };
        let (mut in_ptrs, mut key_ptrs, mut out_ptrs) =
            (ptrs(&mut ins), ptrs(&mut keys), ptrs(&mut outs));
        let mut out = vec![Vec::with_capacity(frames); outs.len()];
        let main = ins.len();
        let mut start = 0;
        while start < frames {
            let n = (frames - start).min(block);
            for (ch, buf) in ins.iter_mut().chain(keys.iter_mut()).enumerate() {
                let from = match ch < main {
                    true => input.get(ch).or(input.get(..main).and_then(<[_]>::last)),
                    false => input.get(ch),
                };
                match from {
                    Some(src) => buf[..n].copy_from_slice(&src[start..start + n]),
                    None => buf[..n].fill(0.0),
                }
            }
            self.lists.output.clear();
            let ctx = &mut *self.lists as *mut Lists as *mut c_void;
            let in_events = clap_input_events {
                ctx,
                size: Some(in_size),
                get: Some(in_get),
            };
            let out_events = clap_output_events {
                ctx,
                try_push: Some(out_push),
            };
            let buffer = |ptrs: &mut [*mut f64]| clap_audio_buffer {
                data32: std::ptr::null_mut(),
                data64: ptrs.as_mut_ptr(),
                channel_count: ptrs.len() as u32,
                latency: 0,
                constant_mask: 0,
            };
            let width = (self.spec.key_in as usize).max(1);
            let mut audio_in = vec![buffer(&mut in_ptrs)];
            audio_in.extend(key_ptrs.chunks_mut(width).map(buffer));
            let given = u32::from(!in_ptrs.is_empty()) + audio_in.len() as u32 - 1;
            let mut audio_out = buffer(&mut out_ptrs);
            let process = clap_process {
                steady_time: -1,
                frames_count: n as u32,
                transport: std::ptr::null(),
                audio_inputs: audio_in.as_ptr(),
                audio_outputs: &mut audio_out,
                audio_inputs_count: given,
                audio_outputs_count: 1,
                in_events: &in_events,
                out_events: &out_events,
            };
            let run = self.raw().process.expect("process");
            assert_ne!(unsafe { run(self.plugin, &process) }, CLAP_PROCESS_ERROR);
            self.lists.input.clear();
            for (ch, buf) in outs.iter().enumerate() {
                out[ch].extend_from_slice(&buf[..n]);
            }
            start += n;
        }
        out
    }

    /// Plays all of `input` (by channel) in blocks of `block` and
    /// gives back everything that came out. Allocates the result.
    pub fn render(&mut self, input: &[Vec<f32>], frames: usize, block: usize) -> Vec<Vec<f32>> {
        let mut out = vec![Vec::with_capacity(frames); self.output.len()];
        let mut start = 0;
        while start < frames {
            let n = (frames - start).min(block);
            let main = self.input.len();
            let all = self.input.iter_mut().chain(self.key.iter_mut());
            for (ch, buf) in all.enumerate() {
                match kit::source(input, main, ch) {
                    Some(src) => buf[..n].copy_from_slice(&src[start..start + n]),
                    None => buf[..n].fill(0.0),
                }
            }
            self.block(n);
            for (ch, buf) in self.output.iter().enumerate() {
                out[ch].extend_from_slice(&buf[..n]);
            }
            start += n;
        }
        out
    }

    /// What the last block sent out.
    pub fn sent(&self) -> &[Out] {
        &self.lists.output
    }

    /// The plain value of the setting a host knows as `id`.
    pub fn value(&self, id: u32) -> Option<f64> {
        let params = self.extension::<clap_plugin_params>(CLAP_EXT_PARAMS);
        let mut out = 0.0;
        unsafe { params.get_value.expect("get_value")(self.plugin, id, &mut out) }.then_some(out)
    }

    /// What the host would save with a project.
    pub fn save(&self) -> Vec<u8> {
        self.save_through(Manner::PLAIN)
    }

    /// The same through a stream of another manner.
    pub fn save_through(&self, manner: Manner) -> Vec<u8> {
        let state = self.extension::<clap_plugin_state>(CLAP_EXT_STATE);
        let mut held: Held = (Vec::new(), 0, manner);
        let stream = clap_ostream {
            ctx: &mut held as *mut Held as *mut c_void,
            write: Some(write),
        };
        assert!(unsafe { state.save.expect("save")(self.plugin, &stream) });
        held.0
    }

    /// The same from a host that says what for, as the format counts
    /// them: 1 a preset, 2 a copy, 3 the project.
    pub fn save_for(&self, what_for: u32) -> Vec<u8> {
        let state = self.extension::<clap_plugin_state_context>(CLAP_EXT_STATE_CONTEXT);
        let mut held: Held = (Vec::new(), 0, Manner::PLAIN);
        let stream = clap_ostream {
            ctx: &mut held as *mut Held as *mut c_void,
            write: Some(write),
        };
        assert!(unsafe { state.save.expect("save")(self.plugin, &stream, what_for) });
        held.0
    }

    /// As a host does that says which project the plugin is in.
    pub fn place(&self, project: &str) {
        let mut step = Step {
            flags: 0,
            kind: 1,
            track_kind: 0,
            index: 0,
            id: [0; 1024],
            name: [0; 256],
            color: [0; 4],
        };
        for (to, from) in step.name.iter_mut().zip(project.bytes()) {
            *to = from as c_char;
        }
        let placed = self.extension::<Placed>(PLACE);
        unsafe { placed.set.expect("set")(self.plugin, &step, 1) };
    }

    pub fn restore(&self, bytes: &[u8]) -> bool {
        self.restore_through(bytes, Manner::PLAIN)
    }

    /// The same through a stream of another manner.
    pub fn restore_through(&self, bytes: &[u8], manner: Manner) -> bool {
        let state = self.extension::<clap_plugin_state>(CLAP_EXT_STATE);
        let mut held: Held = (bytes.to_vec(), 0, manner);
        let stream = clap_istream {
            ctx: &mut held as *mut Held as *mut c_void,
            read: Some(read),
        };
        unsafe { state.load.expect("load")(self.plugin, &stream) }
    }

    pub fn latency(&self) -> u32 {
        let latency = self.extension::<clap_plugin_latency>(CLAP_EXT_LATENCY);
        unsafe { latency.get.expect("get")(self.plugin) }
    }

    /// How many times the plugin has asked to be started again.
    pub fn restarts_asked(&self) -> u32 {
        self.told.restarts.load(Ordering::Relaxed)
    }

    /// As a host does when its own thread is free: calls the plugin
    /// back, if it has asked for that. Whether it had.
    pub fn free(&mut self) -> bool {
        let asked = self.told.called.swap(false, Ordering::AcqRel);
        if asked {
            unsafe { self.raw().on_main_thread.expect("on_main_thread")(self.plugin) };
        }
        asked
    }

    /// As a host does when asked: stops the plugin, starts it again,
    /// and asks how late it now is.
    pub fn restart(&mut self) -> u32 {
        self.process(false);
        self.activate(false);
        self.activate(true);
        self.process(true);
        self.latency()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.process(false);
        self.activate(false);
        let raw = self.raw();
        unsafe {
            raw.destroy.expect("destroy")(self.plugin);
        }
    }
}

fn text(buf: &[c_char]) -> String {
    buf.iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8 as char)
        .collect()
}

/// What every plugin must get right as a CLAP, whatever it does: its
/// parameters are the spec's in their own units, and its state
/// survives a save and a load. Panics with what is wrong.
pub fn conforms<P: Plugin>() {
    let mut host = Host::load::<P>(48_000.0, 256);
    let spec = host.spec;
    let params = host.extension::<clap_plugin_params>(CLAP_EXT_PARAMS);

    // The input, and after it a sidechain that is not the main port.
    let ports = host.extension::<clap_plugin_audio_ports>(CLAP_EXT_AUDIO_PORTS);
    let wanted = u32::from(spec.info.audio_in > 0) + spec.keys;
    assert_eq!(
        unsafe { ports.count.expect("count")(host.plugin, true) },
        wanted
    );
    for index in 1..=spec.keys {
        let mut port: clap_audio_port_info = unsafe { std::mem::zeroed() };
        assert!(unsafe { ports.get.expect("get")(host.plugin, index, true, &mut port) });
        assert_eq!(port.flags & CLAP_AUDIO_PORT_IS_MAIN, 0, "a sidechain");
        assert_eq!(port.channel_count, spec.key_in);
        assert_eq!(port.in_place_pair, clap_sys::id::CLAP_INVALID_ID);
    }

    let count = unsafe { params.count.expect("count")(host.plugin) };
    assert_eq!(count as usize, spec.params.len(), "every setting");
    for (i, p) in spec.params.iter().enumerate() {
        let mut info: clap_param_info = unsafe { std::mem::zeroed() };
        assert!(
            unsafe { params.get_info.expect("get_info")(host.plugin, i as u32, &mut info) },
            "{}",
            p.key
        );
        assert_eq!((info.id, text(&info.name)), (p.id, p.title.to_string()));
        assert_eq!(text(&info.module), p.path(), "{}", p.key);
        assert_eq!(
            (info.min_value, info.max_value, info.default_value),
            (p.plain(0.0), p.plain(1.0), p.default),
            "{}",
            p.key
        );
        assert_eq!(
            host.value(p.id),
            Some(p.default),
            "{} starts at its default",
            p.key
        );
    }

    // Every setting moved, saved, and read back by a fresh instance.
    let moved: Vec<f64> = spec
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| p.plain(0.15 + 0.7 * (i as f64 * 0.37).fract()))
        .collect();
    for (p, &plain) in spec.params.iter().zip(&moved) {
        host.set(p.id, p.normalized(plain));
    }
    host.block(64);
    let saved = host.save();
    let fresh = Host::load::<P>(48_000.0, 256);
    assert!(fresh.restore(&saved), "a saved state loads");
    assert_eq!(fresh.save(), saved, "and saves the same again");
    for (p, &plain) in spec.params.iter().zip(&moved) {
        let got = fresh.value(p.id).unwrap_or(f64::NAN);
        assert!((got - plain).abs() < 1e-6, "{}: {got} for {plain}", p.key);
    }
    assert!(!fresh.restore(b"not a state"), "junk is refused");
}
