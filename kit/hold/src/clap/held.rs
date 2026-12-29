//! A held CLAP, as the thread that made it has it.

use super::editor;
use super::host::{Host, WHO, Who};
use super::library::said;
use super::runs::{Events, Runs, Tongue};
use crate::held::{Asked, Holds, Kind, Owned, Setting};
use crate::runs::{Moved, Plays, Shape};
use crate::{Refused, marks, words};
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
use std::ffi::{CStr, CString, c_char, c_void};
use std::rc::Rc;
use std::sync::Arc;

// The plugin and its host, which both halves have.
pub struct Made {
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

impl crate::held::Made for Made {
    fn ready(&self, rate: f64, block: usize) -> bool {
        let activate = self.raw().activate;
        activate.is_some_and(|activate| unsafe { activate(self.plugin, rate, 1, block as u32) })
    }

    fn rest(&self) {
        if let Some(deactivate) = self.raw().deactivate {
            unsafe { deactivate(self.plugin) };
        }
    }

    fn end(&self) {
        if let Some(destroy) = self.raw().destroy {
            unsafe { destroy(self.plugin) };
        }
    }
}

pub struct Held {
    owned: Owned<Made>,
    shape: Shape,
    tongue: Tongue,
}

impl Held {
    /// One made by `make`, which is given its host. As a `copy` of
    /// another, one of ours is told that it is.
    pub fn new(
        copy: bool,
        make: impl FnOnce(*const clap_host) -> *const clap_plugin,
    ) -> Result<Self, Refused> {
        let host = Host::new(copy);
        let plugin = make(host.raw());
        if plugin.is_null() {
            return Err(Refused::WouldNotStart);
        }
        let mut held = Self {
            owned: Owned::new(Made { plugin, host }),
            shape: Shape::default(),
            tongue: Tongue::Bytes,
        };
        let init = held.raw().init.ok_or(Refused::WouldNotStart)?;
        // One that says no is let go as `held` is.
        if !unsafe { init(plugin) } {
            return Err(Refused::WouldNotStart);
        }
        let tongue = held.asked_tongue();
        held.shape = held.asked_shape(tongue.is_some());
        held.tongue = tongue.unwrap_or(Tongue::Bytes);
        Ok(held)
    }

    pub fn listed_as(&self) -> Kind {
        let words = unsafe { self.raw().desc.as_ref() };
        words.map_or(Kind::Other, |words| unsafe { said(words) }.kind())
    }

    fn made(&self) -> &Made {
        self.owned.made()
    }

    fn raw(&self) -> &clap_plugin {
        self.made().raw()
    }

    fn at(&self) -> *const clap_plugin {
        self.made().plugin
    }

    fn extension<T>(&self, id: &CStr) -> Option<&T> {
        self.made().extension(id)
    }

    // How many channels each of its ports has, the main ones first.
    fn asked_shape(&self, midi: bool) -> Shape {
        let ports = |is_input: bool| -> Vec<(usize, bool)> {
            let Some(ext) = self.extension::<clap_plugin_audio_ports>(CLAP_EXT_AUDIO_PORTS) else {
                return Vec::new();
            };
            let (Some(count), Some(get)) = (ext.count, ext.get) else {
                return Vec::new();
            };
            (0..unsafe { count(self.at(), is_input) })
                .map(|k| {
                    let mut info: clap_audio_port_info = unsafe { std::mem::zeroed() };
                    match unsafe { get(self.at(), k, is_input, &mut info) } {
                        true => (
                            info.channel_count as usize,
                            info.flags & CLAP_AUDIO_PORT_IS_MAIN != 0,
                        ),
                        false => (0, false),
                    }
                })
                .collect()
        };
        let ins = ports(true);
        // An effect whose maker forgot to say which is the main one has
        // it first all the same.
        let no_main =
            ins.first().is_some_and(|(_, main)| !main) && self.listed_as() == Kind::Instrument;
        let channels = |ports: Vec<(usize, bool)>| ports.into_iter().map(|(n, _)| n).collect();
        Shape {
            ins: channels(ins),
            outs: channels(ports(false)),
            midi,
            notes: self.gives_notes(),
            no_main,
        }
    }

    fn gives_notes(&self) -> bool {
        let ext = self.extension::<clap_plugin_note_ports>(CLAP_EXT_NOTE_PORTS);
        let count = ext.and_then(|ext| ext.count);
        count.is_some_and(|count| unsafe { count(self.at(), false) } > 0)
    }

    // How it is told of notes, if it can be. Three bytes say more than
    // the format's own do, which are notes and no controllers.
    fn asked_tongue(&self) -> Option<Tongue> {
        let ext = self.extension::<clap_plugin_note_ports>(CLAP_EXT_NOTE_PORTS)?;
        let mut info: clap_note_port_info = unsafe { std::mem::zeroed() };
        let has = unsafe { ext.count?(self.at(), true) } > 0
            && unsafe { ext.get?(self.at(), 0, true, &mut info) };
        let knows = |dialect| has && info.supported_dialects & dialect != 0;
        match () {
            () if knows(CLAP_NOTE_DIALECT_MIDI | CLAP_NOTE_DIALECT_MIDI_MPE) => Some(Tongue::Bytes),
            () if knows(CLAP_NOTE_DIALECT_CLAP) => Some(Tongue::Own),
            () => None,
        }
    }

    fn flush(&self) -> Vec<Moved> {
        let mut events = Events::new();
        if let Some(flush) = self.params().and_then(|ext| ext.flush) {
            events.given(|ins, outs| unsafe { flush(self.at(), ins, outs) });
        }
        events.moved().to_vec()
    }

    fn params(&self) -> Option<&clap_plugin_params> {
        self.extension(CLAP_EXT_PARAMS)
    }
}

impl Holds for Held {
    fn of_library(&mut self, lives: Arc<()>) {
        self.owned.of_library(lives);
    }

    fn shape(&self) -> Shape {
        self.shape.clone()
    }

    fn out_names(&self) -> Vec<String> {
        let ext = self.extension::<clap_plugin_audio_ports>(CLAP_EXT_AUDIO_PORTS);
        let get = ext.and_then(|ext| ext.get);
        let name = |k| {
            let mut info: clap_audio_port_info = unsafe { std::mem::zeroed() };
            let has = get.is_some_and(|get| unsafe { get(self.at(), k, false, &mut info) });
            if has {
                words(&info.name)
            } else {
                String::new()
            }
        };
        (0..self.shape.outs.len() as u32).map(name).collect()
    }

    // They are all on in this format, always.
    fn every_output(&self, _on: bool) {}

    fn start(&mut self, rate: f64, block: usize) -> Result<Box<dyn Plays>, Refused> {
        self.owned.start(rate, block)?;
        // It says so while it is started, where it is later than it
        // was, and whoever starts it asks how late it is after.
        self.made().host.marks.done(marks::LATENCY);
        let runs = Runs::new(self.owned.made().clone(), &self.shape, self.tongue, rate);
        Ok(Box::new(runs))
    }

    fn uid(&self) -> Option<u64> {
        let who = self.extension::<Who>(WHO)?;
        Some(unsafe { who.uid?(self.at()) })
    }

    fn tend(&self) -> Asked {
        let host = &self.made().host;
        let mut marks = host.marks.take();
        if marks & marks::CALLBACK != 0
            && let Some(call) = self.raw().on_main_thread
        {
            unsafe { call(self.at()) };
            // One that asks for another has it next time.
            let more = host.marks.take();
            host.marks.ask(more & marks::CALLBACK);
            marks |= more;
        }
        let has = |mark: u32| marks & mark != 0;
        // While it is ready to play this is the audio thread's to do,
        // and each block does it.
        let moved = match has(marks::FLUSH) && !self.owned.is_ready() {
            true => self.flush(),
            false => Vec::new(),
        };
        Asked {
            restart: has(marks::RESTART),
            latency: has(marks::LATENCY),
            changed: has(marks::DIRTY),
            values: has(marks::VALUES),
            settings: has(marks::SETTINGS),
            moved,
        }
    }

    fn latency(&self) -> u32 {
        self.made()
            .extension::<clap_plugin_latency>(CLAP_EXT_LATENCY)
            .and_then(|ext| ext.get)
            .map_or(0, |get| unsafe { get(self.at()) })
    }

    fn tail(&self) -> Option<u32> {
        let get = self
            .extension::<clap_plugin_tail>(CLAP_EXT_TAIL)
            .and_then(|ext| ext.get);
        let tail = get.map_or(0, |get| unsafe { get(self.at()) });
        (tail < i32::MAX as u32).then_some(tail)
    }

    fn rendering(&self, on: bool) -> bool {
        let mode = match on {
            true => CLAP_RENDER_OFFLINE,
            false => CLAP_RENDER_REALTIME,
        };
        self.made()
            .extension::<clap_plugin_render>(CLAP_EXT_RENDER)
            .and_then(|ext| ext.set)
            .is_some_and(|set| unsafe { set(self.at(), mode) })
    }

    fn on_track(&self, name: &str) {
        self.made().host.name_track(name);
        let changed = self
            .extension::<clap_plugin_track_info>(CLAP_EXT_TRACK_INFO)
            .or_else(|| self.extension(CLAP_EXT_TRACK_INFO_COMPAT))
            .and_then(|ext| ext.changed);
        if let Some(changed) = changed {
            unsafe { changed(self.at()) };
        }
    }

    fn settings(&self) -> Vec<Setting> {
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

    fn value(&self, id: u32) -> Option<f64> {
        let get = self.params()?.get_value?;
        let mut value = 0.0;
        unsafe { get(self.at(), id, &mut value) }.then_some(value)
    }

    fn words(&self, id: u32, value: f64) -> Option<String> {
        let say = self.params()?.value_to_text?;
        let mut room = [0 as c_char; 256];
        let said = unsafe { say(self.at(), id, value, room.as_mut_ptr(), room.len() as u32) };
        said.then(|| words(&room))
    }

    fn read(&self, id: u32, written: &str) -> Option<f64> {
        let read = self.params()?.text_to_value?;
        let written = CString::new(written).ok()?;
        let mut value = 0.0;
        unsafe { read(self.at(), id, written.as_ptr(), &mut value) }.then_some(value)
    }

    fn save(&self) -> Result<Vec<u8>, Refused> {
        let save = self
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

    fn open(&self, kept: &[u8]) -> Result<(), Refused> {
        let load = self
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

    fn has_editor(&self) -> bool {
        editor::has(self.made())
    }

    fn editor(&self) -> Result<Rc<dyn crate::editor::Shows>, Refused> {
        editor::open(self.made())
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
        shows: has(CLAP_PARAM_IS_READONLY),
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
