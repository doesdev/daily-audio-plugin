//! The plugin instance. `Core` is everything about it that does not
//! depend on the plugin's type, and sits first in `Instance<P>` so the
//! extensions can reach it through the pointer the host passes back
//! without knowing `P`. Only making, activating, running and freeing
//! the instance are generic.

use crate::{params, ports, transport};
use clap_sys::events::*;
use clap_sys::ext::latency::{CLAP_EXT_LATENCY, clap_host_latency, clap_plugin_latency};
use clap_sys::ext::params::{CLAP_EXT_PARAMS, CLAP_PARAM_RESCAN_VALUES, clap_host_params};
use clap_sys::ext::render::{
    CLAP_EXT_RENDER, CLAP_RENDER_OFFLINE, clap_plugin_render, clap_plugin_render_mode,
};
use clap_sys::ext::track_info::{
    CLAP_EXT_TRACK_INFO, CLAP_EXT_TRACK_INFO_COMPAT, CLAP_TRACK_INFO_HAS_TRACK_COLOR,
    CLAP_TRACK_INFO_HAS_TRACK_NAME, clap_host_track_info, clap_plugin_track_info, clap_track_info,
};
use clap_sys::host::clap_host;
use clap_sys::plugin::{clap_plugin, clap_plugin_descriptor};
use clap_sys::process::{
    CLAP_PROCESS_CONTINUE, CLAP_PROCESS_ERROR, clap_process, clap_process_status,
};
use kit::{
    BEGIN, Call, Desk, END, Event, Keep, Param, Plugin, Runner, SET, Sample, Shared, Sort, Spec,
};
use kit_webui::songs::Keeper;
use std::cell::UnsafeCell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

#[repr(C)]
pub struct Core {
    raw: clap_plugin,
    host: *const clap_host,
    pub spec: Spec,
    /// Settings and meters, readable from any thread.
    pub shared: Arc<Shared>,
    /// What the plugin keeps with a project beyond its settings.
    pub keep: Arc<Keep>,
    /// Has it kept with what each song used, as its project is saved.
    pub songs: Keeper,
    // The plugin's own side off the audio thread, if it has one.
    desk: Option<Desk>,
    /// How the plugin reads a state its older build wrote.
    pub adopt: kit::state::Adopt,
    // Stopped, and waited for, when the instance goes.
    linking: OnceLock<Option<kit::link::Running>>,
    // The latency activate last told the host of.
    latency: AtomicU32,
    // Whether the host last said it is rendering to a file.
    rendering: AtomicBool,
    // Between activate and deactivate.
    active: AtomicBool,
    #[cfg(windows)]
    pub gui: std::cell::RefCell<Option<crate::gui::Gui>>,
}

#[repr(C)]
struct Instance<P: Plugin> {
    core: Core,
    // The audio thread's alone, between activate and deactivate.
    runner: UnsafeCell<Option<Runner<P>>>,
}

impl Core {
    /// The instance behind a pointer the host passes back.
    ///
    /// # Safety
    /// `plugin` must be one `create` returned and not yet destroyed.
    pub unsafe fn from<'a>(plugin: *const clap_plugin) -> Option<&'a Self> {
        let plugin = unsafe { plugin.as_ref()? };
        unsafe { (plugin.plugin_data as *const Self).as_ref() }
    }

    /// The setting the host knows as `id`.
    pub fn setting(&self, id: u32) -> Option<&'static Param> {
        self.spec.setting_of(id).map(|i| &self.spec.params[i])
    }

    /// Asks the host which track this is on and passes its name to
    /// where linking reads it. Main thread only, as the host's side
    /// of this is; a host that does not say leaves things as they are.
    pub fn read_track(&self) {
        let Some((host, ext)) = self
            .host_extension::<clap_host_track_info>(CLAP_EXT_TRACK_INFO)
            .or_else(|| self.host_extension(CLAP_EXT_TRACK_INFO_COMPAT))
        else {
            return;
        };
        let Some(get) = ext.get else {
            return;
        };
        let mut info: clap_track_info = unsafe { std::mem::zeroed() };
        if !unsafe { get(host, &mut info) } {
            return;
        }
        if info.flags & CLAP_TRACK_INFO_HAS_TRACK_COLOR != 0 {
            let [red, green, blue] =
                [info.color.red, info.color.green, info.color.blue].map(u32::from);
            let links = &self.shared.scope().links;
            links.set_colour(Some(red << 16 | green << 8 | blue));
        }
        if info.flags & CLAP_TRACK_INFO_HAS_TRACK_NAME == 0 {
            return;
        }
        // Whatever the host wrote, it ends inside the buffer.
        let last = info.name.len() - 1;
        info.name[last] = 0;
        let name = unsafe { CStr::from_ptr(info.name.as_ptr()) };
        self.shared.scope().links.set_track(&name.to_string_lossy());
    }

    pub fn host_extension<T>(&self, id: &CStr) -> Option<(&clap_host, &T)> {
        let host = unsafe { self.host.as_ref() }?;
        let get = host.get_extension?;
        let ext = unsafe { get(host, id.as_ptr()) } as *const T;
        Some((host, unsafe { ext.as_ref() }?))
    }

    /// Asks the host to call `flush` (or `process`) soon, to hear about
    /// the editor's gestures.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn request_flush(&self) {
        if let Some((host, ext)) = self.host_extension::<clap_host_params>(CLAP_EXT_PARAMS)
            && let Some(flush) = ext.request_flush
        {
            unsafe { flush(host) };
        }
    }

    /// Tells the host every value may have changed, as after a load.
    pub fn rescan_values(&self) {
        if let Some((host, ext)) = self.host_extension::<clap_host_params>(CLAP_EXT_PARAMS)
            && let Some(rescan) = ext.rescan
        {
            unsafe { rescan(host, CLAP_PARAM_RESCAN_VALUES) };
        }
    }
}

impl<P: Plugin> Instance<P> {
    unsafe fn from<'a>(plugin: *const clap_plugin) -> Option<&'a Self> {
        let plugin = unsafe { plugin.as_ref()? };
        unsafe { (plugin.plugin_data as *const Self).as_ref() }
    }
}

/// A new instance for `host`, as the factory's `create_plugin` gives.
pub fn create<P: Plugin>(
    desc: *const clap_plugin_descriptor,
    host: *const clap_host,
) -> *const clap_plugin {
    let spec = Spec::of::<P>();
    let shared = Arc::new(Shared::new(&spec));
    // A new instance opens with the preset a person has chosen for
    // it, and whatever they have kept as a default for one setting
    // holds over that. It can keep one in the same place.
    if let Some(dir) = kit_webui::presets::dir(&spec) {
        kit_webui::presets::start(&spec, &dir, &shared);
    }
    let defaults = kit::defaults::dir();
    if let Some(dir) = &defaults {
        kit::defaults::apply(dir, &shared, &spec);
    }
    shared.scope().links.keep_in(defaults);
    shared.scope().sends.open();
    let keep = Arc::new(Keep::of::<P>());
    shared.scope().looks.open(spec, &keep);
    let desk = Desk::of::<P>(&shared, &keep);
    let instance = Box::new(Instance::<P> {
        core: Core {
            raw: clap_plugin {
                desc,
                plugin_data: std::ptr::null_mut(),
                init: Some(init),
                destroy: Some(destroy::<P>),
                activate: Some(activate::<P>),
                deactivate: Some(deactivate::<P>),
                start_processing: Some(start_processing),
                stop_processing: Some(stop_processing),
                reset: Some(reset::<P>),
                process: Some(process::<P>),
                get_extension: Some(get_extension),
                on_main_thread: Some(on_main_thread),
            },
            host,
            spec,
            linking: OnceLock::new(),
            shared,
            songs: Keeper::new(spec, P::adopt),
            desk,
            keep,
            adopt: P::adopt,
            latency: AtomicU32::new(0),
            rendering: AtomicBool::new(false),
            active: AtomicBool::new(false),
            #[cfg(windows)]
            gui: std::cell::RefCell::new(None),
        },
        runner: UnsafeCell::new(None),
    });
    let raw = Box::into_raw(instance);
    unsafe {
        (*raw).core.raw.plugin_data = raw as *mut c_void;
        &(*raw).core.raw
    }
}

// The host, to be asked for what may be asked of it from any thread.
#[derive(Clone, Copy)]
struct Asked(*const clap_host);

// Safety: only `request_callback` and `request_restart` are asked of
// it, which the format lets any thread do, and nobody has one of these
// once the instance has gone (`destroy`).
unsafe impl Send for Asked {}
unsafe impl Sync for Asked {}

impl Asked {
    fn call_back(&self) {
        if let Some(host) = unsafe { self.0.as_ref() }
            && let Some(ask) = host.request_callback
        {
            unsafe { ask(host) };
        }
    }

    fn restart(&self) {
        if let Some(host) = unsafe { self.0.as_ref() }
            && let Some(ask) = host.request_restart
        {
            unsafe { ask(host) };
        }
    }
}

// The first call in which the host may be asked for anything.
unsafe extern "C" fn init(plugin: *const clap_plugin) -> bool {
    let Some(core) = (unsafe { Core::from(plugin) }) else {
        return false;
    };
    let _going = core.shared.calls().asked(Call::Begin, &[]);
    // Not before now: a copy says nothing to the others, and only here
    // may the host be asked whether it is one.
    if core.host_extension::<c_void>(crate::held::COPY).is_some() {
        core.shared.scope().links.keep_quiet();
    }
    core.shared.calls().speaks("CLAP");
    if let Some(name) = unsafe { core.host.as_ref() }.map(|host| host.name)
        && !name.is_null()
    {
        let name = unsafe { std::ffi::CStr::from_ptr(name) };
        core.songs.is_held_by(&name.to_string_lossy());
        let version = unsafe { (*core.host).version };
        let version = match version.is_null() {
            true => c"",
            false => unsafe { std::ffi::CStr::from_ptr(version) },
        };
        let said = [name, version].map(std::ffi::CStr::to_string_lossy);
        core.shared.calls().is_held_by(said.join(" ").trim());
    }
    core.linking
        .get_or_init(|| kit::link::start(&core.shared, core.spec));
    let Some(desk) = &core.desk else { return true };
    let host = Asked(core.host);
    core.shared
        .scope()
        .on_later(Some(Arc::new(move |scope: &kit::Scope| {
            if scope.restart_due() {
                host.restart();
            }
        })));
    desk.knock_with(move || host.call_back());
    true
}

unsafe extern "C" fn destroy<P: Plugin>(plugin: *const clap_plugin) {
    let Some(this) = (unsafe { Instance::<P>::from(plugin) }) else {
        return;
    };

    drop(this.core.shared.calls().asked(Call::End, &[]));
    // The scope may be held for longer than the host is there.
    this.core.shared.scope().on_later(None);
    #[cfg(windows)]
    crate::gui::close(&this.core);
    drop(unsafe { Box::from_raw(this as *const Instance<P> as *mut Instance<P>) });
}

unsafe extern "C" fn activate<P: Plugin>(
    plugin: *const clap_plugin,
    rate: f64,
    min: u32,
    max: u32,
) -> bool {
    let Some(this) = (unsafe { Instance::<P>::from(plugin) }) else {
        return false;
    };

    // As a VST3 says it, so that the two read alike.
    let mode = match this.core.rendering.load(Ordering::Acquire) {
        true => 2.0,
        false => 0.0,
    };
    let numbers = [rate, f64::from(max), mode, f64::from(min)];
    let _going = this.core.shared.calls().asked(Call::Setup, &numbers);
    if let Some(desk) = &this.core.desk {
        desk.reach().errands();
    }
    let common = this.core.desk.as_ref().and_then(Desk::common);
    let mut runner = Runner::<P>::joined(rate as f32, (max as usize).max(1), common.as_ref());
    // The settings as they are now, which a project or the editor may
    // have changed since the plugin was last running: it is prepared
    // for them, playing or rendering, and not for its defaults. A host
    // asked to start it again for a new latency does it here.
    this.core.shared.scope().sends.tend(&this.core.shared);
    let rendering = this.core.rendering.load(Ordering::Acquire);
    this.core.shared.sounding(&mut runner.params, rendering);
    runner.watch(this.core.shared.scope());
    match rendering {
        true => runner.set_rendering(true),
        false => runner.settle(),
    }
    runner.keep(this.core.keep.clone());
    if let Some(back) = this.core.desk.as_ref().and_then(Desk::back) {
        runner.send_back_to(back);
    }
    // The host tells of a track's name only when it changes: this is
    // the first chance, on the main thread, to ask what it is now.
    this.core.read_track();
    // The latency may change only here; the host hears of it at once.
    let latency = runner.latency();
    unsafe { *this.runner.get() = Some(runner) };
    this.core.active.store(true, Ordering::Release);
    let was = this.core.latency.swap(latency, Ordering::AcqRel);
    if was != latency
        && let Some((host, ext)) = this
            .core
            .host_extension::<clap_host_latency>(CLAP_EXT_LATENCY)
        && let Some(changed) = ext.changed
    {
        unsafe { changed(host) };
    }
    true
}

unsafe extern "C" fn deactivate<P: Plugin>(plugin: *const clap_plugin) {
    if let Some(this) = unsafe { Instance::<P>::from(plugin) } {
        let _going = this.core.shared.calls().asked(Call::Active, &[0.0]);
        this.core.active.store(false, Ordering::Release);
        unsafe { *this.runner.get() = None };
    }
}

unsafe extern "C" fn start_processing(plugin: *const clap_plugin) -> bool {
    if let Some(core) = unsafe { Core::from(plugin) } {
        drop(core.shared.calls().asked(Call::Processing, &[1.0]));
    }
    true
}

unsafe extern "C" fn stop_processing(plugin: *const clap_plugin) {
    if let Some(core) = unsafe { Core::from(plugin) } {
        drop(core.shared.calls().asked(Call::Processing, &[0.0]));
    }
}

unsafe extern "C" fn reset<P: Plugin>(plugin: *const clap_plugin) {
    if let Some(this) = unsafe { Instance::<P>::from(plugin) }
        && let Some(runner) = unsafe { (*this.runner.get()).as_mut() }
    {
        let _going = this.core.shared.calls().asked(Call::Reset, &[]);
        runner.reset();
    }
}

unsafe extern "C" fn on_main_thread(plugin: *const clap_plugin) {
    // Not held: the instance may go while one of them is done.
    let reach = unsafe { Core::from(plugin) }
        .and_then(|core| core.desk.as_ref())
        .map(Desk::reach);
    if let Some(reach) = reach {
        reach.errands();
    }
}

unsafe extern "C" fn get_extension(_: *const clap_plugin, id: *const c_char) -> *const c_void {
    if id.is_null() {
        return std::ptr::null();
    }

    let id = unsafe { CStr::from_ptr(id) };
    params::extension(id)
        .or_else(|| ports::extension(id))
        .or_else(|| (id == CLAP_EXT_LATENCY).then_some(&LATENCY as *const _ as *const c_void))
        .or_else(|| (id == CLAP_EXT_RENDER).then_some(&RENDER as *const _ as *const c_void))
        .or_else(|| {
            (id == CLAP_EXT_TRACK_INFO || id == CLAP_EXT_TRACK_INFO_COMPAT)
                .then_some(&TRACK as *const _ as *const c_void)
        })
        .or_else(|| {
            (id == crate::place::PLACE)
                .then_some(&crate::place::PLACED as *const _ as *const c_void)
        })
        .or_else(|| {
            (id == crate::held::WHO).then_some(&crate::held::SAYS_WHO as *const _ as *const c_void)
        })
        .or_else(|| extension_gui(id))
        .unwrap_or(std::ptr::null())
}

#[cfg(windows)]
fn extension_gui(id: &CStr) -> Option<*const c_void> {
    crate::gui::extension(id)
}

#[cfg(not(windows))]
fn extension_gui(_: &CStr) -> Option<*const c_void> {
    None
}

static LATENCY: clap_plugin_latency = clap_plugin_latency { get: Some(latency) };

// The host says here whether it is rendering to a file.
static RENDER: clap_plugin_render = clap_plugin_render {
    has_hard_realtime_requirement: Some(needs_real_time),
    set: Some(set_render),
};

unsafe extern "C" fn needs_real_time(_: *const clap_plugin) -> bool {
    false
}

// A plugin may be later when rendering, and lateness may only change
// while it is not running, so one that is running asks to be started
// again: the new mode is taken up in `activate`.
unsafe extern "C" fn set_render(plugin: *const clap_plugin, mode: clap_plugin_render_mode) -> bool {
    let Some(core) = (unsafe { Core::from(plugin) }) else {
        return false;
    };
    let on = mode == CLAP_RENDER_OFFLINE;
    let _going = core
        .shared
        .calls()
        .asked(Call::Render, &[f64::from(u8::from(on))]);
    let was = core.rendering.swap(on, Ordering::AcqRel);
    if was != on
        && core.active.load(Ordering::Acquire)
        && let Some(host) = unsafe { core.host.as_ref() }
        && let Some(restart) = host.request_restart
    {
        unsafe { restart(host) };
    }
    true
}

// The host calls this when the plugin's track is renamed or moved.
static TRACK: clap_plugin_track_info = clap_plugin_track_info {
    changed: Some(track_changed),
};

unsafe extern "C" fn track_changed(plugin: *const clap_plugin) {
    if let Some(core) = unsafe { Core::from(plugin) } {
        core.read_track();
    }
}

unsafe extern "C" fn latency(plugin: *const clap_plugin) -> u32 {
    let Some(core) = (unsafe { Core::from(plugin) }) else {
        return 0;
    };
    let late = core.latency.load(Ordering::Relaxed);
    core.shared.calls().answered(late);
    late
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

fn push<T>(out: *const clap_output_events, event: &T) -> bool {
    let Some(out) = (unsafe { out.as_ref() }) else {
        return false;
    };
    let Some(try_push) = out.try_push else {
        return false;
    };

    unsafe { try_push(out, event as *const T as *const clap_event_header) }
}

// The host's events for a block, each as the header it starts with.
fn headers<'a>(in_events: *const clap_input_events) -> impl Iterator<Item = &'a clap_event_header> {
    let events = unsafe { in_events.as_ref() };
    let (size, get) = events.map_or((None, None), |e| (e.size, e.get));
    let count = match (events, size) {
        (Some(e), Some(size)) => unsafe { size(e) },
        _ => 0,
    };
    (0..count)
        .filter_map(move |i| unsafe { get?(events?, i).as_ref() })
        .filter(|head| head.space_id == CLAP_CORE_EVENT_SPACE_ID)
}

/// A keyboard's notes and messages from the host's events, as MIDI 1.0
/// bytes at their sample offsets: CLAP notes, pressure on one of them
/// and raw MIDI.
fn keys<'a>(in_events: *const clap_input_events) -> impl Iterator<Item = Event> + 'a {
    headers(in_events).filter_map(|head| {
        let offset = head.time;
        let note = |status: u8| {
            let n = unsafe { &*(head as *const clap_event_header as *const clap_event_note) };
            let velocity = (n.velocity.clamp(0.0, 1.0) * 127.0).round() as u8;
            // At nought a note that starts would read as one that ends,
            // and one that is cut off was not let go of at any speed.
            let velocity = match head.type_ {
                CLAP_EVENT_NOTE_ON => velocity.max(1),
                CLAP_EVENT_NOTE_OFF => velocity,
                _ => 0,
            };
            let data = [
                status | (n.channel.max(0) as u8 & 0x0F),
                n.key.clamp(0, 127) as u8,
                velocity,
            ];
            Some(Event { offset, data })
        };
        match head.type_ {
            CLAP_EVENT_NOTE_ON => note(0x90),
            CLAP_EVENT_NOTE_OFF | CLAP_EVENT_NOTE_CHOKE => note(0x80),
            CLAP_EVENT_NOTE_EXPRESSION => {
                let e = unsafe {
                    &*(head as *const clap_event_header as *const clap_event_note_expression)
                };
                // On a note told only by the host's number for it there
                // is no key to say.
                let on_key = e.expression_id == CLAP_NOTE_EXPRESSION_PRESSURE && e.key >= 0;
                on_key.then(|| Event {
                    offset,
                    data: [
                        0xA0 | (e.channel.max(0) as u8 & 0x0F),
                        e.key.min(127) as u8,
                        (e.value.clamp(0.0, 1.0) * 127.0).round() as u8,
                    ],
                })
            }
            CLAP_EVENT_MIDI => {
                let m = unsafe { &*(head as *const clap_event_header as *const clap_event_midi) };
                Some(Event {
                    offset,
                    data: m.data,
                })
            }
            _ => None,
        }
    })
}

/// Host automation in, the editor's gestures out: what both `process`
/// and `flush` do with parameters.
pub fn exchange(core: &Core, in_events: *const clap_input_events, out: *const clap_output_events) {
    for head in headers(in_events).filter(|h| h.type_ == CLAP_EVENT_PARAM_VALUE) {
        let event =
            unsafe { &*(head as *const clap_event_header as *const clap_event_param_value) };
        if let Some(index) = core.spec.setting_of(event.param_id) {
            let norm = core.spec.params[index].normalized(event.value);
            core.shared.set(index, norm);
        }
    }

    for (index, p) in core.spec.params.iter().enumerate() {
        let what = core.shared.take_edit(index);
        if what == 0 {
            continue;
        }

        let gesture = |kind: u16| clap_event_param_gesture {
            header: header::<clap_event_param_gesture>(0, kind),
            param_id: p.id,
        };
        if what & BEGIN != 0 {
            push(out, &gesture(CLAP_EVENT_PARAM_GESTURE_BEGIN));
        }
        if what & SET != 0
            && let Some(norm) = core.shared.value(index)
        {
            let set = clap_event_param_value {
                header: header::<clap_event_param_value>(0, CLAP_EVENT_PARAM_VALUE),
                param_id: p.id,
                cookie: std::ptr::null_mut(),
                note_id: -1,
                port_index: -1,
                channel: -1,
                key: -1,
                value: p.plain(norm),
            };
            push(out, &set);
        }
        if what & END != 0 {
            push(out, &gesture(CLAP_EVENT_PARAM_GESTURE_END));
        }
    }
}

// A host's singles or its doubles: where a port keeps each.
trait Held: Sample {
    fn of(port: &clap_sys::audio_buffer::clap_audio_buffer) -> *mut *mut Self;
}

impl Held for f32 {
    fn of(port: &clap_sys::audio_buffer::clap_audio_buffer) -> *mut *mut Self {
        port.data32
    }
}

impl Held for f64 {
    fn of(port: &clap_sys::audio_buffer::clap_audio_buffer) -> *mut *mut Self {
        port.data64
    }
}

// The first port's channel pointers, or none when there is no port.
unsafe fn channels<'a, T: Held>(
    buffers: *const clap_sys::audio_buffer::clap_audio_buffer,
    count: u32,
) -> &'a [*mut T] {
    let Some(port) = (unsafe { buffers.as_ref() }).filter(|_| count > 0) else {
        return &[];
    };
    let held = T::of(port);
    if held.is_null() || port.channel_count == 0 {
        return &[];
    }
    unsafe { std::slice::from_raw_parts(held, port.channel_count as usize) }
}

// One block's sound, in the host's singles or its doubles. Each piece
// of input is read in full before its output is written: the host
// may hand the same buffers in and out.
unsafe fn pass<P: Plugin, T: Held>(core: &Core, runner: &mut Runner<P>, process: &clap_process) {
    let n = process.frames_count as usize;
    let ins = unsafe { channels::<T>(process.audio_inputs, process.audio_inputs_count) };
    // The sidechains are the input ports after the first, as many
    // as the host gives of them.
    let width = (core.spec.key_in as usize).max(1);
    let given = (process.audio_inputs_count.max(1) as usize - 1).min(core.spec.keys as usize);
    let key_of = |input: usize| match input < given {
        true => unsafe { channels::<T>(process.audio_inputs.add(1 + input), 1) },
        false => &[],
    };
    let main = core.spec.info.audio_in as usize;
    let outs = unsafe { channels::<T>(process.audio_outputs, process.audio_outputs_count) };
    let made = core.spec.info.audio_out as usize;
    let rate = runner.rate();
    T::run(
        runner,
        n,
        transport::read(unsafe { process.transport.as_ref() }, rate),
        |ch, start, into| {
            let src = match ch < main {
                true => ins.get(ch).or(ins.last()),
                false => {
                    let key = key_of((ch - main) / width);
                    key.get((ch - main) % width).or(key.last())
                }
            }
            .filter(|p| !p.is_null());
            match src {
                Some(&p) => into.copy_from_slice(unsafe {
                    std::slice::from_raw_parts(p.add(start), into.len())
                }),
                None => into.fill(T::default()),
            }
        },
        |ch, start, from| {
            if let Some(&p) = outs.get(ch).filter(|p| !p.is_null()) {
                unsafe { std::slice::from_raw_parts_mut(p.add(start), from.len()) }
                    .copy_from_slice(from);
            }
        },
        |midi| {
            let event = clap_event_midi {
                header: header::<clap_event_midi>(midi.offset, CLAP_EVENT_MIDI),
                port_index: 0,
                data: midi.data,
            };
            push(process.out_events, &event);
        },
    );
    // Channels the host has that the plugin does not make.
    for &p in outs
        .get(made..)
        .unwrap_or(&[])
        .iter()
        .filter(|p| !p.is_null())
    {
        unsafe { std::slice::from_raw_parts_mut(p, n) }.fill(T::default());
    }
}

unsafe extern "C" fn process<P: Plugin>(
    plugin: *const clap_plugin,
    process: *const clap_process,
) -> clap_process_status {
    let (Some(this), Some(process)) = (unsafe { Instance::<P>::from(plugin) }, unsafe {
        process.as_ref()
    }) else {
        return CLAP_PROCESS_ERROR;
    };
    let Some(runner) = (unsafe { (*this.runner.get()).as_mut() }) else {
        return CLAP_PROCESS_ERROR;
    };

    let core = &this.core;
    let sort = match core.rendering.load(Ordering::Relaxed) {
        true => Sort::Rendering,
        false => Sort::Playing,
    };
    core.shared
        .calls()
        .block(process.frames_count as usize, sort);
    // A controller moves the setting that has learned it, before the
    // host is told what moved and the block reads its settings.
    for midi in keys(process.in_events).filter(|m| m.data[0] & 0xF0 == 0xB0) {
        core.shared.controller(midi.data[1], midi.data[2]);
    }
    exchange(core, process.in_events, process.out_events);
    runner.hear(&core.shared);
    // Notes are only for a plugin that asked for them, or one whose
    // sidechain can be made of them.
    let hears = core.spec.info.midi_in || core.spec.keys > 0;
    for midi in keys(process.in_events).filter(|_| hears) {
        runner.push(midi);
    }

    // Every port says it takes doubles and that all ports are given
    // alike (`ports.rs`), so what the output is given in is what the
    // block is in.
    let fine = process.audio_outputs_count > 0
        && unsafe { process.audio_outputs.as_ref() }
            .is_some_and(|port| port.data32.is_null() && !port.data64.is_null());
    match fine {
        true => unsafe { pass::<P, f64>(core, runner, process) },
        false => unsafe { pass::<P, f32>(core, runner, process) },
    }

    for (i, &value) in runner.meters().iter().enumerate() {
        core.shared.set_meter(i, value);
    }
    // The settings may now ask for another latency than the plugin
    // was started with. With nothing held in the editor, the host is
    // asked, once, to start it again: it may be asked from any thread.
    if core.shared.scope().restart_due()
        && let Some(host) = unsafe { core.host.as_ref() }
        && let Some(restart) = host.request_restart
    {
        unsafe { restart(host) };
    }
    CLAP_PROCESS_CONTINUE
}
