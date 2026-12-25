//! The half of a held plugin that plays. Everything a block needs is
//! made when it is started, so that a block allocates nothing here.

use crate::held::Made;
use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::events::*;
use clap_sys::process::{CLAP_PROCESS_ERROR, clap_process};
use std::ffi::c_void;
use std::sync::Arc;

// The most a block can be told, and can tell of.
const MOST: usize = 1024;

/// How many channels each port has, the main one first.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shape {
    pub ins: Vec<usize>,
    pub outs: Vec<usize>,
    pub midi: bool,
}

/// A setting that was moved in the plugin's own editor, or by itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    pub id: u32,
    pub what: What,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    /// A person took hold of it.
    Begin,
    /// Where it is now, in its own units.
    To(f64),
    /// And let go.
    End,
}

// An event for the plugin: each starts with its header.
#[derive(Clone, Copy)]
enum Told {
    Value(clap_event_param_value),
    Midi(clap_event_midi),
}

impl Told {
    fn header(&self) -> &clap_event_header {
        match self {
            Self::Value(e) => &e.header,
            Self::Midi(e) => &e.header,
        }
    }

    fn header_mut(&mut self) -> &mut clap_event_header {
        match self {
            Self::Value(e) => &mut e.header,
            Self::Midi(e) => &mut e.header,
        }
    }
}

/// What a plugin is told, and what it tells, in one block.
pub(crate) struct Events(Box<Lists>);

struct Lists {
    told: Vec<Told>,
    moved: Vec<Moved>,
}

impl Events {
    pub fn new() -> Self {
        Self(Box::new(Lists {
            told: Vec::with_capacity(MOST),
            moved: Vec::with_capacity(MOST),
        }))
    }

    pub fn moved(&self) -> &[Moved] {
        &self.0.moved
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
        None => std::ptr::null(),
    }
}

unsafe extern "C" fn push(
    list: *const clap_output_events,
    event: *const clap_event_header,
) -> bool {
    let moved = unsafe { &mut *std::ptr::addr_of_mut!((*((*list).ctx as *mut Lists)).moved) };
    let Some(head) = (unsafe { event.as_ref() }) else {
        return false;
    };
    // What it makes of its own that a chain has no use for, notes for
    // one, is taken and let go.
    if head.space_id != CLAP_CORE_EVENT_SPACE_ID {
        return true;
    }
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

// The ports of one side: each channel's sound, and where the plugin
// finds it.
struct Ports {
    sound: Vec<Vec<Vec<f32>>>,
    at: Vec<Vec<*mut f32>>,
    raw: Vec<clap_audio_buffer>,
}

impl Ports {
    fn of(channels: &[usize], block: usize) -> Self {
        let blank = |n: &usize| clap_audio_buffer {
            data32: std::ptr::null_mut(),
            data64: std::ptr::null_mut(),
            channel_count: *n as u32,
            latency: 0,
            constant_mask: 0,
        };
        Self {
            sound: channels
                .iter()
                .map(|n| vec![vec![0.0; block]; *n])
                .collect(),
            at: channels
                .iter()
                .map(|n| vec![std::ptr::null_mut(); *n])
                .collect(),
            raw: channels.iter().map(blank).collect(),
        }
    }

    // Points at every channel afresh: they are lent out between blocks.
    fn point(&mut self) -> *mut clap_audio_buffer {
        let all = self.sound.iter_mut().zip(&mut self.at).zip(&mut self.raw);
        for ((sound, at), raw) in all {
            for (channel, at) in sound.iter_mut().zip(at.iter_mut()) {
                *at = channel.as_mut_ptr();
            }
            raw.data32 = at.as_mut_ptr();
            raw.constant_mask = 0;
        }
        self.raw.as_mut_ptr()
    }

    fn silence(&mut self) {
        self.sound
            .iter_mut()
            .flatten()
            .for_each(|channel| channel.fill(0.0));
    }
}

/// A plugin that plays. It goes to the audio thread and is let go
/// anywhere else, which is what stops it.
pub struct Runs {
    made: Arc<Made>,
    ins: Ports,
    outs: Ports,
    events: Events,
    midi: bool,
    block: usize,
    // Whether it has been told that blocks are coming.
    going: bool,
    frames: i64,
}

// One thread at a time has it, and it is all that thread uses.
unsafe impl Send for Runs {}

impl Runs {
    pub(crate) fn new(made: Arc<Made>, shape: &Shape, block: usize) -> Self {
        Self {
            made,
            ins: Ports::of(&shape.ins, block),
            outs: Ports::of(&shape.outs, block),
            events: Events::new(),
            midi: shape.midi,
            block,
            going: false,
            frames: 0,
        }
    }

    /// Channel `ch` of the sound for the next block.
    pub fn input(&mut self, ch: usize) -> &mut [f32] {
        &mut self.ins.sound[0][ch]
    }

    /// Channel `ch` of sidechain `key`, the first being nought.
    pub fn key(&mut self, key: usize, ch: usize) -> &mut [f32] {
        &mut self.ins.sound[1 + key][ch]
    }

    /// Channel `ch` of what came out of the last block.
    pub fn output(&self, ch: usize) -> &[f32] {
        &self.outs.sound[0][ch]
    }

    /// Moves a setting `at` a frame of the next block, in its own
    /// units. False when there is no more room in the block.
    pub fn set(&mut self, id: u32, value: f64, at: u32) -> bool {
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

    /// A message from a keyboard or a controller, `at` a frame of the
    /// next block. False for a plugin that takes none.
    pub fn midi(&mut self, data: [u8; 3], at: u32) -> bool {
        self.midi
            && self.events.tell(Told::Midi(clap_event_midi {
                header: header::<clap_event_midi>(at, CLAP_EVENT_MIDI),
                port_index: 0,
                data,
            }))
    }

    /// Settings the plugin moved by itself in the last block, as its
    /// editor does.
    pub fn moved(&self) -> &[Moved] {
        self.events.moved()
    }

    /// Plays `frames`, with where the song is if that is known.
    /// Whether it did: what comes out is silence when it did not.
    pub fn block(&mut self, frames: usize, song: Option<&clap_event_transport>) -> bool {
        self.outs.silence();
        if frames == 0 || frames > self.block {
            return false;
        }
        let (made, plugin) = (&self.made, self.made.plugin);
        if !self.going {
            let start = made.raw().start_processing;
            self.going = start.is_none_or(|f| made.host.as_audio(|| unsafe { f(plugin) }));
        }
        let Some(process) = made.raw().process.filter(|_| self.going) else {
            return false;
        };

        self.events.within(frames);
        let (ins, outs) = (self.ins.point(), self.outs.point());
        let (many_in, many_out) = (self.ins.raw.len(), self.outs.raw.len());
        let steady_time = self.frames;
        let done = self.events.given(|in_events, out_events| {
            let block = clap_process {
                steady_time,
                frames_count: frames as u32,
                transport: song.map_or(std::ptr::null(), |song| song),
                audio_inputs: ins,
                audio_outputs: outs,
                audio_inputs_count: many_in as u32,
                audio_outputs_count: many_out as u32,
                in_events,
                out_events,
            };
            made.host.as_audio(|| unsafe { process(plugin, &block) })
        });
        self.frames += frames as i64;
        if done == CLAP_PROCESS_ERROR {
            self.outs.silence();
            return false;
        }
        true
    }

    /// Has it forget what it has heard.
    pub fn reset(&mut self) {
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
