//! One plugin, as the thread that made it has it.

use crate::editor::Shown;
use crate::host::{self, Host, WHO, Who};
use crate::runs::{Events, Moved, Runs, Shape};
use crate::{Refused, words};
use clap_sys::ext::audio_ports::*;
use clap_sys::ext::latency::{CLAP_EXT_LATENCY, clap_plugin_latency};
use clap_sys::ext::note_ports::*;
use clap_sys::ext::params::*;
use clap_sys::ext::render::*;
use clap_sys::ext::state::{CLAP_EXT_STATE, clap_plugin_state};
use clap_sys::ext::tail::{CLAP_EXT_TAIL, clap_plugin_tail};
use clap_sys::ext::track_info::*;
use clap_sys::host::clap_host;
use clap_sys::plugin::clap_plugin;
use clap_sys::stream::{clap_istream, clap_ostream};
use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

// The plugin and its host, which both halves have.
pub(crate) struct Made {
    pub plugin: *const clap_plugin,
    pub host: Box<Host>,
}

// What each thread may ask of it is kept to by the two halves.
unsafe impl Send for Made {}
unsafe impl Sync for Made {}

impl Made {
    pub fn raw(&self) -> &clap_plugin {
        unsafe { &*self.plugin }
    }

    pub fn extension<T>(&self, id: &CStr) -> Option<&T> {
        let get = self.raw().get_extension?;
        unsafe { (get(self.plugin, id.as_ptr()) as *const T).as_ref() }
    }
}

/// A setting of a held plugin, in its own words and units.
#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    pub id: u32,
    pub title: String,
    /// Where it is among the others, as a path.
    pub group: String,
    pub lo: f64,
    pub hi: f64,
    pub default: f64,
    /// Whether it is whole numbers only.
    pub stepped: bool,
    /// Whether a host may move it.
    pub can_be_moved: bool,
    /// Whether its maker would rather it was not shown.
    pub hidden: bool,
    /// Whether it is the plugin's own bypass.
    pub bypass: bool,
}

/// What a plugin has asked for since it was last tended.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Asked {
    /// To be stopped and started again.
    pub restart: bool,
    /// To be asked how late it is.
    pub latency: bool,
    /// That what it saves is not what it saved.
    pub changed: bool,
    /// To have the values of its settings read again.
    pub values: bool,
    /// To have its settings themselves read again.
    pub settings: bool,
    /// What was moved in its editor while it was not playing. While it
    /// plays, `Runs::moved` tells of it.
    pub moved: Vec<Moved>,
}

/// A plugin, made and held. It stays on the thread that made it.
pub struct Held {
    made: Arc<Made>,
    shape: Shape,
    // Between being made ready to play and being let rest.
    ready: bool,
    // Its editor, while that is open and after.
    shown: RefCell<Option<Rc<Shown>>>,
    _here: PhantomData<*const ()>,
}

impl Held {
    /// One made by `make`, which is given its host. For a plugin from
    /// a file, `Library::make`.
    pub fn of(make: impl FnOnce(*const clap_host) -> *const clap_plugin) -> Result<Self, Refused> {
        Self::with(Host::new(false), make)
    }

    /// The same as a copy of another, which it stands in for or is
    /// tried in place of: one of ours then says nothing to the others
    /// and sends them no sound. Another maker's knows no difference.
    pub fn copy_of(
        make: impl FnOnce(*const clap_host) -> *const clap_plugin,
    ) -> Result<Self, Refused> {
        Self::with(Host::new(true), make)
    }

    fn with(
        host: Box<Host>,
        make: impl FnOnce(*const clap_host) -> *const clap_plugin,
    ) -> Result<Self, Refused> {
        let plugin = make(host.raw());
        if plugin.is_null() {
            return Err(Refused::WouldNotStart);
        }
        let made = Made { plugin, host };
        let mut held = Self {
            made: Arc::new(made),
            shape: Shape::default(),
            ready: false,
            shown: RefCell::default(),
            _here: PhantomData,
        };
        let init = held.raw().init.ok_or(Refused::WouldNotStart)?;
        // One that says no is let go as `held` is.
        if !unsafe { init(plugin) } {
            return Err(Refused::WouldNotStart);
        }
        held.shape = held.asked_shape();
        Ok(held)
    }

    pub(crate) fn made(&self) -> &Arc<Made> {
        &self.made
    }

    pub(crate) fn shown(&self) -> Option<Rc<Shown>> {
        self.shown.borrow().clone()
    }

    pub(crate) fn shows(&self, shown: Rc<Shown>) {
        *self.shown.borrow_mut() = Some(shown);
    }

    fn raw(&self) -> &clap_plugin {
        self.made.raw()
    }

    fn at(&self) -> *const clap_plugin {
        self.made.plugin
    }

    // How many channels each of its ports has, the main ones first.
    fn asked_shape(&self) -> Shape {
        let ports = |is_input: bool| -> Vec<usize> {
            let Some(ext) = self
                .made
                .extension::<clap_plugin_audio_ports>(CLAP_EXT_AUDIO_PORTS)
            else {
                return Vec::new();
            };
            let (Some(count), Some(get)) = (ext.count, ext.get) else {
                return Vec::new();
            };
            (0..unsafe { count(self.at(), is_input) })
                .map(|k| {
                    let mut info: clap_audio_port_info = unsafe { std::mem::zeroed() };
                    match unsafe { get(self.at(), k, is_input, &mut info) } {
                        true => info.channel_count as usize,
                        false => 0,
                    }
                })
                .collect()
        };
        Shape {
            ins: ports(true),
            outs: ports(false),
            midi: self.takes_midi().unwrap_or(false),
        }
    }

    fn takes_midi(&self) -> Option<bool> {
        let ext = self
            .made
            .extension::<clap_plugin_note_ports>(CLAP_EXT_NOTE_PORTS)?;
        let mut info: clap_note_port_info = unsafe { std::mem::zeroed() };
        let has = unsafe { ext.count?(self.at(), true) } > 0
            && unsafe { ext.get?(self.at(), 0, true, &mut info) };
        Some(has && info.supported_dialects & CLAP_NOTE_DIALECT_MIDI != 0)
    }

    /// The number one of ours goes by among the others while it lives,
    /// for whoever would look at it (`kit::look`). `None` for another
    /// maker's, and for one of ours that was built before it could say.
    pub fn uid(&self) -> Option<u64> {
        let who = self.made.extension::<Who>(WHO)?;
        Some(unsafe { who.uid?(self.at()) }).filter(|uid| *uid != 0)
    }

    /// How many channels its sound has, in and out.
    pub fn channels(&self) -> (usize, usize) {
        let first = |ports: &[usize]| ports.first().copied().unwrap_or(0);
        (first(&self.shape.ins), first(&self.shape.outs))
    }

    /// How many channels each of its sidechains has.
    pub fn keys(&self) -> &[usize] {
        self.shape.ins.get(1..).unwrap_or(&[])
    }

    /// Makes it ready to play blocks of up to `block` at `rate`, and
    /// gives the half of it that does. Dropping that is how it is
    /// stopped, anywhere but in the audio thread's own time.
    pub fn start(&mut self, rate: f64, block: usize) -> Result<Runs, Refused> {
        if !self.rest() {
            return Err(Refused::Running);
        }
        let activate = self.raw().activate.ok_or(Refused::WouldNotRun)?;
        let block = block.max(1);
        if !unsafe { activate(self.at(), rate, 1, block as u32) } {
            return Err(Refused::WouldNotRun);
        }
        self.ready = true;
        Ok(Runs::new(self.made.clone(), &self.shape, block))
    }

    // Lets it rest if nothing is playing it. Whether nothing is.
    fn rest(&mut self) -> bool {
        // Not a count: this also waits for what the other half did last.
        if Arc::get_mut(&mut self.made).is_none() {
            return false;
        }
        if std::mem::take(&mut self.ready)
            && let Some(deactivate) = self.raw().deactivate
        {
            unsafe { deactivate(self.at()) };
        }
        true
    }

    /// To be called now and then: does what the plugin has asked to
    /// have done here, and says what else it asked for.
    pub fn tend(&self) -> Asked {
        let mut marks = self.made.host.take();
        if marks & host::CALLBACK != 0
            && let Some(call) = self.raw().on_main_thread
        {
            unsafe { call(self.at()) };
            // One that asks for another has it next time.
            let more = self.made.host.take();
            self.made.host.ask(more & host::CALLBACK);
            marks |= more;
        }
        let has = |mark: u32| marks & mark != 0;
        // While it is ready to play this is the audio thread's to do,
        // and each block does it.
        let moved = match has(host::FLUSH) && !self.ready {
            true => self.flush(),
            false => Vec::new(),
        };
        Asked {
            restart: has(host::RESTART),
            latency: has(host::LATENCY),
            changed: has(host::DIRTY),
            values: has(host::VALUES),
            settings: has(host::SETTINGS),
            moved,
        }
    }

    fn flush(&self) -> Vec<Moved> {
        let mut events = Events::new();
        if let Some(flush) = self.params().and_then(|ext| ext.flush) {
            events.given(|ins, outs| unsafe { flush(self.at(), ins, outs) });
        }
        events.moved().to_vec()
    }

    /// How late it is, in frames. Asked again once it is started.
    pub fn latency(&self) -> u32 {
        self.made
            .extension::<clap_plugin_latency>(CLAP_EXT_LATENCY)
            .and_then(|ext| ext.get)
            .map_or(0, |get| unsafe { get(self.at()) })
    }

    /// How long it rings on after its sound ends, in frames. `None` is
    /// for as long as it likes.
    pub fn tail(&self) -> Option<u32> {
        let get = self
            .made
            .extension::<clap_plugin_tail>(CLAP_EXT_TAIL)
            .and_then(|ext| ext.get);
        let tail = get.map_or(0, |get| unsafe { get(self.at()) });
        (tail < i32::MAX as u32).then_some(tail)
    }

    /// Says whether it is rendered to a file or played. One that is
    /// later in a render asks to be started again. Whether it took it.
    pub fn rendering(&self, on: bool) -> bool {
        let mode = match on {
            true => CLAP_RENDER_OFFLINE,
            false => CLAP_RENDER_REALTIME,
        };
        self.made
            .extension::<clap_plugin_render>(CLAP_EXT_RENDER)
            .and_then(|ext| ext.set)
            .is_some_and(|set| unsafe { set(self.at(), mode) })
    }

    /// Says which track it is on.
    pub fn on_track(&self, name: &str) {
        self.made.host.name_track(name);
        let changed = self
            .made
            .extension::<clap_plugin_track_info>(CLAP_EXT_TRACK_INFO)
            .or_else(|| self.made.extension(CLAP_EXT_TRACK_INFO_COMPAT))
            .and_then(|ext| ext.changed);
        if let Some(changed) = changed {
            unsafe { changed(self.at()) };
        }
    }

    fn params(&self) -> Option<&clap_plugin_params> {
        self.made.extension(CLAP_EXT_PARAMS)
    }

    /// Every setting it tells a host of, in its own order.
    pub fn settings(&self) -> Vec<Setting> {
        let Some((count, get)) = self.params().and_then(|ext| ext.count.zip(ext.get_info)) else {
            return Vec::new();
        };
        (0..unsafe { count(self.at()) })
            .filter_map(|k| {
                let mut info: clap_param_info = unsafe { std::mem::zeroed() };
                unsafe { get(self.at(), k, &mut info) }.then(|| setting(&info))
            })
            .collect()
    }

    /// Where a setting is, in its own units.
    pub fn value(&self, id: u32) -> Option<f64> {
        let get = self.params()?.get_value?;
        let mut value = 0.0;
        unsafe { get(self.at(), id, &mut value) }.then_some(value)
    }

    /// What the plugin calls a value of one of its settings.
    pub fn words(&self, id: u32, value: f64) -> Option<String> {
        let say = self.params()?.value_to_text?;
        let mut room = [0 as c_char; 256];
        let said = unsafe { say(self.at(), id, value, room.as_mut_ptr(), room.len() as u32) };
        said.then(|| words(&room))
    }

    /// The value it makes of what a person wrote for a setting.
    pub fn read(&self, id: u32, written: &str) -> Option<f64> {
        let read = self.params()?.text_to_value?;
        let written = CString::new(written).ok()?;
        let mut value = 0.0;
        unsafe { read(self.at(), id, written.as_ptr(), &mut value) }.then_some(value)
    }

    /// What it would have a project keep.
    pub fn save(&self) -> Result<Vec<u8>, Refused> {
        let save = self
            .made
            .extension::<clap_plugin_state>(CLAP_EXT_STATE)
            .and_then(|ext| ext.save)
            .ok_or(Refused::WouldNotSave)?;
        let mut kept: Vec<u8> = Vec::new();
        let stream = clap_ostream {
            ctx: &mut kept as *mut Vec<u8> as *mut c_void,
            write: Some(write),
        };
        match unsafe { save(self.at(), &stream) } {
            true => Ok(kept),
            false => Err(Refused::WouldNotSave),
        }
    }

    /// Opens it as it was when `kept` was saved.
    pub fn open(&self, kept: &[u8]) -> Result<(), Refused> {
        let load = self
            .made
            .extension::<clap_plugin_state>(CLAP_EXT_STATE)
            .and_then(|ext| ext.load)
            .ok_or(Refused::NotItsState)?;
        let mut left = kept;
        let stream = clap_istream {
            ctx: &mut left as *mut &[u8] as *mut c_void,
            read: Some(read),
        };
        match unsafe { load(self.at(), &stream) } {
            true => Ok(()),
            false => Err(Refused::NotItsState),
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(shown) = self.shown() {
            shown.close();
        }
        if !self.rest() {
            // Its other half is still in the audio thread's hands: it
            // is left alive for good, which costs what it holds. To
            // free it would be to free what is being played.
            std::mem::forget(self.made.clone());
            return;
        }
        if let Some(destroy) = self.raw().destroy {
            unsafe { destroy(self.at()) };
        }
    }
}

fn setting(info: &clap_param_info) -> Setting {
    let has = |flag: u32| info.flags & flag != 0;
    Setting {
        id: info.id,
        title: words(&info.name),
        group: words(&info.module),
        lo: info.min_value,
        hi: info.max_value,
        default: info.default_value,
        stepped: has(CLAP_PARAM_IS_STEPPED),
        can_be_moved: has(CLAP_PARAM_IS_AUTOMATABLE) && !has(CLAP_PARAM_IS_READONLY),
        hidden: has(CLAP_PARAM_IS_HIDDEN),
        bypass: has(CLAP_PARAM_IS_BYPASS),
    }
}

unsafe extern "C" fn write(stream: *const clap_ostream, from: *const c_void, size: u64) -> i64 {
    let kept = unsafe { &mut *((*stream).ctx as *mut Vec<u8>) };
    if size > 0 {
        kept.extend_from_slice(unsafe { std::slice::from_raw_parts(from.cast(), size as usize) });
    }
    size as i64
}

unsafe extern "C" fn read(stream: *const clap_istream, into: *mut c_void, size: u64) -> i64 {
    let left = unsafe { &mut *((*stream).ctx as *mut &[u8]) };
    let take = (size as usize).min(left.len());
    let (now, later) = left.split_at(take);
    unsafe { std::ptr::copy_nonoverlapping(now.as_ptr(), into.cast(), take) };
    *left = later;
    take as i64
}
