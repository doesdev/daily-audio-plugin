//! The half of a held CLAP that plays.

use super::held::Made;
use super::song;
use crate::Song;
use crate::runs::{MOST, Moved, Note, Notes, Plays, Ports, Shape, What, let_go, struck};
use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::events::*;
use clap_sys::process::{CLAP_PROCESS_ERROR, clap_process};
use std::ffi::c_void;
use std::sync::Arc;

// An event for the plugin: each starts with its header.
#[derive(Clone, Copy)]
enum Told {
    Value(clap_event_param_value),
    Midi(clap_event_midi),
    Note(clap_event_note),
}

/// How a plugin is told of notes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tongue {
    /// As the three bytes a keyboard sends.
    Bytes,
    /// As the format's own notes.
    Own,
}

impl Told {
    fn header(&self) -> &clap_event_header {
        match self {
            Self::Value(e) => &e.header,
            Self::Midi(e) => &e.header,
            Self::Note(e) => &e.header,
        }
    }

    fn header_mut(&mut self) -> &mut clap_event_header {
        match self {
            Self::Value(e) => &mut e.header,
            Self::Midi(e) => &mut e.header,
            Self::Note(e) => &mut e.header,
        }
    }
}

/// What a plugin is told, and what it tells, in one block.
pub struct Events(Box<Lists>);

struct Lists {
    told: Vec<Told>,
    moved: Vec<Moved>,
    notes: Notes,
}

impl Events {
    pub fn new() -> Self {
        Self(Box::new(Lists {
            told: Vec::with_capacity(MOST),
            moved: Vec::with_capacity(MOST),
            notes: Notes::new(),
        }))
    }

    pub fn moved(&self) -> &[Moved] {
        &self.0.moved
    }

    pub fn notes(&self) -> &[Note] {
        self.0.notes.all()
    }

    // In after all that are not later: a plugin is told things in the
    // order they happen.
    fn tell(&mut self, one: Told) -> bool {
        let told = &mut self.0.told;
        if told.len() == told.capacity() {
            return false;
        }
        let at = told.partition_point(|e| e.header().time <= one.header().time);
        told.insert(at, one);
        true
    }

    // None may be past the end of the block it is told in.
    fn within(&mut self, frames: usize) {
        let last = frames.saturating_sub(1) as u32;
        for one in &mut self.0.told {
            let head = one.header_mut();
            head.time = head.time.min(last);
        }
    }

    /// Hands both lists to `f`, and is ready for the next once it is
    /// done.
    pub fn given<T>(
        &mut self,
        f: impl FnOnce(*const clap_input_events, *const clap_output_events) -> T,
    ) -> T {
        self.0.moved.clear();
        self.0.notes.clear();
        let ctx = &mut *self.0 as *mut Lists as *mut c_void;
        let ins = clap_input_events {
            ctx,
            size: Some(size),
            get: Some(get),
        };
        let outs = clap_output_events {
            ctx,
            try_push: Some(push),
        };
        let done = f(&ins, &outs);
        self.0.told.clear();
        done
    }
}

unsafe extern "C" fn size(list: *const clap_input_events) -> u32 {
    let lists = unsafe { &*((*list).ctx as *const Lists) };
    lists.told.len() as u32
}

unsafe extern "C" fn get(list: *const clap_input_events, k: u32) -> *const clap_event_header {
    let lists = unsafe { &*((*list).ctx as *const Lists) };
    match lists.told.get(k as usize) {
        Some(Told::Value(e)) => e as *const _ as *const clap_event_header,
        Some(Told::Midi(e)) => e as *const _ as *const clap_event_header,
        Some(Told::Note(e)) => e as *const _ as *const clap_event_header,
        None => std::ptr::null(),
    }
}

unsafe extern "C" fn push(
    list: *const clap_output_events,
    event: *const clap_event_header,
) -> bool {
    let lists = unsafe { (*list).ctx as *mut Lists };
    let moved = unsafe { &mut *std::ptr::addr_of_mut!((*lists).moved) };
    let notes = unsafe { &mut *std::ptr::addr_of_mut!((*lists).notes) };
    let Some(head) = (unsafe { event.as_ref() }) else {
        return false;
    };
    // What it makes of its own that a chain has no use for is taken and
    // let go.
    if head.space_id != CLAP_CORE_EVENT_SPACE_ID {
        return true;
    }
    let note = || unsafe { &*(event as *const clap_event_note) };
    let gesture = || unsafe { &*(event as *const clap_event_param_gesture) }.param_id;
    let one = match head.type_ {
        CLAP_EVENT_PARAM_VALUE => {
            let value = unsafe { &*(event as *const clap_event_param_value) };
            Moved {
                id: value.param_id,
                what: What::To(value.value),
            }
        }
        CLAP_EVENT_PARAM_GESTURE_BEGIN => Moved {
            id: gesture(),
            what: What::Begin,
        },
        CLAP_EVENT_PARAM_GESTURE_END => Moved {
            id: gesture(),
            what: What::End,
        },
        CLAP_EVENT_MIDI => {
            let midi = unsafe { &*(event as *const clap_event_midi) };
            return notes.add(head.time, midi.data);
        }
        CLAP_EVENT_NOTE_ON => {
            let (channel, key) = (note().channel, note().key);
            // It says of no one note that it is struck.
            return key < 0 || notes.add(head.time, struck(channel.max(0), key, note().velocity));
        }
        CLAP_EVENT_NOTE_OFF | CLAP_EVENT_NOTE_CHOKE => {
            let (channel, key) = (note().channel, note().key);
            return notes.add(head.time, let_go(channel, key, note().velocity));
        }
        _ => return true,
    };
    if moved.len() == moved.capacity() {
        return false;
    }
    moved.push(one);
    true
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

pub struct Runs {
    made: Arc<Made>,
    ins: Vec<clap_audio_buffer>,
    outs: Vec<clap_audio_buffer>,
    events: Events,
    // Whether it has been told that blocks are coming.
    going: bool,
    tongue: Tongue,
    frames: i64,
    rate: f64,
}

// Where the plugin finds each port's channels, which are lent out
// between blocks.
fn point(raw: &mut [clap_audio_buffer], ports: &mut Ports) -> *mut clap_audio_buffer {
    ports.point();
    for (raw, at) in raw.iter_mut().zip(&mut ports.at) {
        raw.data32 = at.as_mut_ptr();
        raw.constant_mask = 0;
    }
    match raw.is_empty() {
        true => std::ptr::null_mut(),
        false => raw.as_mut_ptr(),
    }
}

impl Runs {
    pub fn new(made: Arc<Made>, shape: &Shape, tongue: Tongue, rate: f64) -> Self {
        let blank = |n: &usize| clap_audio_buffer {
            data32: std::ptr::null_mut(),
            data64: std::ptr::null_mut(),
            channel_count: *n as u32,
            latency: 0,
            constant_mask: 0,
        };
        Self {
            made,
            ins: shape.ins.iter().map(blank).collect(),
            outs: shape.outs.iter().map(blank).collect(),
            events: Events::new(),
            going: false,
            tongue,
            frames: 0,
            rate,
        }
    }
}

impl Plays for Runs {
    fn set(&mut self, id: u32, value: f64, at: u32) -> bool {
        self.events.tell(Told::Value(clap_event_param_value {
            header: header::<clap_event_param_value>(at, CLAP_EVENT_PARAM_VALUE),
            param_id: id,
            cookie: std::ptr::null_mut(),
            note_id: -1,
            port_index: -1,
            channel: -1,
            key: -1,
            value,
        }))
    }

    fn midi(&mut self, data: [u8; 3], at: u32) -> bool {
        if self.tongue == Tongue::Bytes {
            return self.events.tell(Told::Midi(clap_event_midi {
                header: header::<clap_event_midi>(at, CLAP_EVENT_MIDI),
                port_index: 0,
                data,
            }));
        }
        let [status, key, hard] = data;
        let kind = match status & 0xF0 {
            0x90 if hard > 0 => CLAP_EVENT_NOTE_ON,
            0x80 | 0x90 => CLAP_EVENT_NOTE_OFF,
            _ => return false,
        };
        self.events.tell(Told::Note(clap_event_note {
            header: header::<clap_event_note>(at, kind),
            note_id: -1,
            port_index: 0,
            channel: i16::from(status & 0x0F),
            key: i16::from(key),
            velocity: f64::from(hard) / 127.0,
        }))
    }

    fn moved(&self) -> &[Moved] {
        self.events.moved()
    }

    fn notes(&self) -> &[Note] {
        self.events.notes()
    }

    fn block(
        &mut self,
        frames: usize,
        ins: &mut Ports,
        outs: &mut Ports,
        song: Option<&Song>,
    ) -> bool {
        let (made, plugin) = (&self.made, self.made.plugin);
        if !self.going {
            let start = made.raw().start_processing;
            self.going = start.is_none_or(|f| made.host.as_audio(|| unsafe { f(plugin) }));
        }
        let Some(process) = made.raw().process.filter(|_| self.going) else {
            return false;
        };

        self.events.within(frames);
        let song = song.map(|song| song::write(song, self.rate));
        let (ins, outs) = (point(&mut self.ins, ins), point(&mut self.outs, outs));
        let (many_in, many_out) = (self.ins.len(), self.outs.len());
        let steady_time = self.frames;
        let done = self.events.given(|in_events, out_events| {
            let block = clap_process {
                steady_time,
                frames_count: frames as u32,
                transport: song.as_ref().map_or(std::ptr::null(), |song| song),
                audio_inputs: ins,
                audio_outputs: outs,
                audio_inputs_count: many_in as u32,
                audio_outputs_count: many_out as u32,
                in_events,
                out_events,
            };
            made.host.as_audio(|| unsafe { process(plugin, &block) })
        });
        self.events.0.notes.within(frames);
        self.frames += frames as i64;
        done != CLAP_PROCESS_ERROR
    }

    fn reset(&mut self) {
        let (made, plugin) = (&self.made, self.made.plugin);
        if let Some(reset) = made.raw().reset {
            made.host.as_audio(|| unsafe { reset(plugin) });
        }
    }
}

impl Drop for Runs {
    fn drop(&mut self) {
        let (made, plugin) = (&self.made, self.made.plugin);
        if let Some(stop) = made.raw().stop_processing.filter(|_| self.going) {
            made.host.as_audio(|| unsafe { stop(plugin) });
        }
    }
}
