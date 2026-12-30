//! A host for tests: loads a plugin through its factory the way a DAW
//! does and plays it a block at a time. Everything a block needs is
//! made up front, so `block` itself never allocates and an allocation
//! counted across it is the plugin's.

use crate::{Factory, class_id};
use kit::{Event as Midi, Plugin, Role, Spec};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::Arc;
use vst3::Steinberg::Vst::ChannelContext::IInfoListenerTrait;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper, Interface};

const QUEUES: usize = 1024;

// One parameter's change for a block: an id and a single point.
#[derive(Default)]
struct Queue {
    id: Cell<ParamID>,
    point: Cell<Option<f64>>,
    // The sample in the block the point is at.
    offset: Cell<i32>,
}

impl Class for Queue {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for Queue {
    unsafe fn getParameterId(&self) -> ParamID {
        self.id.get()
    }

    unsafe fn getPointCount(&self) -> i32 {
        i32::from(self.point.get().is_some())
    }

    unsafe fn getPoint(&self, index: i32, offset: *mut i32, value: *mut ParamValue) -> tresult {
        let (0, Some(point)) = (index, self.point.get()) else {
            return kResultFalse;
        };
        unsafe {
            *offset = self.offset.get();
            *value = point;
        }
        kResultTrue
    }

    unsafe fn addPoint(&self, _offset: i32, value: ParamValue, index: *mut i32) -> tresult {
        self.point.set(Some(value));
        if !index.is_null() {
            unsafe { *index = 0 };
        }
        kResultOk
    }
}

// The changes of a block, in either direction: a pool of queues and
// how many are in use.
struct Changes {
    queues: Vec<(ComWrapper<Queue>, ComPtr<IParamValueQueue>)>,
    used: Cell<usize>,
}

impl Changes {
    fn new() -> Self {
        let queues = (0..QUEUES)
            .map(|_| {
                let queue = ComWrapper::new(Queue::default());
                let ptr = queue.to_com_ptr().expect("queue");
                (queue, ptr)
            })
            .collect();
        Self {
            queues,
            used: Cell::new(0),
        }
    }

    fn take(&self, id: ParamID) -> Option<&(ComWrapper<Queue>, ComPtr<IParamValueQueue>)> {
        let slot = self.queues.get(self.used.get())?;
        slot.0.id.set(id);
        slot.0.point.set(None);
        slot.0.offset.set(0);
        self.used.set(self.used.get() + 1);
        Some(slot)
    }
}

impl Class for Changes {
    type Interfaces = (IParameterChanges,);
}

impl IParameterChangesTrait for Changes {
    unsafe fn getParameterCount(&self) -> i32 {
        self.used.get() as i32
    }

    unsafe fn getParameterData(&self, index: i32) -> *mut IParamValueQueue {
        let used = &self.queues[..self.used.get()];
        used.get(index as usize)
            .map_or(std::ptr::null_mut(), |q| q.1.as_ptr())
    }

    unsafe fn addParameterData(
        &self,
        id: *const ParamID,
        index: *mut i32,
    ) -> *mut IParamValueQueue {
        let Some(id) = (unsafe { id.as_ref() }) else {
            return std::ptr::null_mut();
        };
        let at = self.used.get();
        let Some(slot) = self.take(*id) else {
            return std::ptr::null_mut();
        };
        if !index.is_null() {
            unsafe { *index = at as i32 };
        }
        slot.1.as_ptr()
    }
}

// Notes for a block, in or out, in a list sized up front.
struct Notes(RefCell<Vec<Event>>);

impl Class for Notes {
    type Interfaces = (IEventList,);
}

impl IEventListTrait for Notes {
    unsafe fn getEventCount(&self) -> i32 {
        self.0.borrow().len() as i32
    }

    unsafe fn getEvent(&self, index: i32, e: *mut Event) -> tresult {
        match (self.0.borrow().get(index as usize), unsafe { e.as_mut() }) {
            (Some(ev), Some(out)) => {
                *out = *ev;
                kResultOk
            }
            _ => kResultFalse,
        }
    }

    unsafe fn addEvent(&self, e: *mut Event) -> tresult {
        let mut list = self.0.borrow_mut();
        match unsafe { e.as_ref() } {
            Some(ev) if list.len() < list.capacity() => {
                list.push(*ev);
                kResultOk
            }
            _ => kResultFalse,
        }
    }
}

/// How a host's stream behaves, since hosts differ: how much it
/// gives or takes in one call, and whether a read that reaches the
/// end is called a failure though it handed over what there was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Manner {
    pub at_a_time: usize,
    pub fails_at_the_end: bool,
}

impl Manner {
    /// Everything asked for at once, and strict about the end.
    pub const PLAIN: Self = Self {
        at_a_time: usize::MAX,
        fails_at_the_end: true,
    };
}

// A stream over bytes in memory, for saved state.
struct Stream(RefCell<(Vec<u8>, usize)>, Manner);

impl Stream {
    fn of(bytes: &[u8], manner: Manner) -> Self {
        Self(RefCell::new((bytes.to_vec(), 0)), manner)
    }
}

// The same from a host that says what the stream is for.
struct Said {
    stream: Stream,
    list: ComPtr<IAttributeList>,
}

impl Class for Said {
    type Interfaces = (IBStream, IStreamAttributes);
}

impl IBStreamTrait for Said {
    unsafe fn read(&self, buffer: *mut c_void, n: i32, read: *mut i32) -> tresult {
        unsafe { self.stream.read(buffer, n, read) }
    }

    unsafe fn write(&self, buffer: *mut c_void, n: i32, written: *mut i32) -> tresult {
        unsafe { self.stream.write(buffer, n, written) }
    }

    unsafe fn seek(&self, pos: int64, mode: i32, result: *mut int64) -> tresult {
        unsafe { self.stream.seek(pos, mode, result) }
    }

    unsafe fn tell(&self, pos: *mut int64) -> tresult {
        unsafe { self.stream.tell(pos) }
    }
}

impl IStreamAttributesTrait for Said {
    unsafe fn getFileName(&self, _name: *mut String128) -> tresult {
        kResultFalse
    }

    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.list.as_ptr()
    }
}

impl Class for Stream {
    type Interfaces = (IBStream,);
}

impl IBStreamTrait for Stream {
    unsafe fn read(&self, buffer: *mut c_void, n: i32, read: *mut i32) -> tresult {
        let mut held = self.0.borrow_mut();
        let (bytes, at) = &mut *held;
        let asked = (n.max(0) as usize).min(self.1.at_a_time);
        let take = asked.min(bytes.len() - *at);
        unsafe { std::ptr::copy_nonoverlapping(bytes[*at..].as_ptr(), buffer.cast(), take) };
        *at += take;
        if !read.is_null() {
            unsafe { *read = take as i32 };
        }
        // As the stricter hosts do: a read that ran into the end is a
        // failure, though what there was has been handed over.
        match take < asked && self.1.fails_at_the_end {
            true => kResultFalse,
            false => kResultOk,
        }
    }

    unsafe fn write(&self, buffer: *mut c_void, n: i32, written: *mut i32) -> tresult {
        let take = (n.max(0) as usize).min(self.1.at_a_time);
        let from = unsafe { std::slice::from_raw_parts(buffer as *const u8, take) };
        self.0.borrow_mut().0.extend_from_slice(from);
        if !written.is_null() {
            unsafe { *written = take as i32 };
        }
        kResultOk
    }

    unsafe fn seek(&self, _pos: i64, _mode: i32, _result: *mut i64) -> tresult {
        kNotImplemented
    }

    unsafe fn tell(&self, _pos: *mut i64) -> tresult {
        kNotImplemented
    }
}

// The controller's way to its host. Only a plea to be started again
// is kept: its flags, in the order they came.
struct Asked(RefCell<Vec<i32>>);

// A host that says what it goes by, and has nothing to give.
struct Name(&'static str);

impl Class for Name {
    type Interfaces = (IHostApplication,);
}

impl IHostApplicationTrait for Name {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        let name = unsafe { &mut *name };
        let own = self.0.encode_utf16().chain([0]);
        name.iter_mut().zip(own).for_each(|(to, c)| *to = c as _);
        kResultOk
    }

    unsafe fn createInstance(&self, _: *mut TUID, _: *mut TUID, _: *mut *mut c_void) -> tresult {
        kNoInterface
    }
}

impl Class for Asked {
    type Interfaces = (IComponentHandler,);
}

impl IComponentHandlerTrait for Asked {
    unsafe fn beginEdit(&self, _id: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn performEdit(&self, _id: ParamID, _value: ParamValue) -> tresult {
        kResultOk
    }

    unsafe fn endEdit(&self, _id: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn restartComponent(&self, flags: i32) -> tresult {
        self.0.borrow_mut().push(flags);
        kResultOk
    }
}

/// A plugin loaded through its factory, set up and switched on.
pub struct Host {
    pub spec: Spec,
    component: ComPtr<IComponent>,
    proc: ComPtr<IAudioProcessor>,
    pub controller: ComPtr<IEditController>,
    // The next block's input and the last block's output, by channel.
    // Never resized: the pointers below are into them.
    input: Vec<Vec<f32>>,
    output: Vec<Vec<f32>>,
    in_ptrs: Vec<*mut f32>,
    out_ptrs: Vec<*mut f32>,
    key: Vec<Vec<f32>>,
    key_ptrs: Vec<*mut f32>,
    changes_in: (ComWrapper<Changes>, ComPtr<IParameterChanges>),
    changes_out: (ComWrapper<Changes>, ComPtr<IParameterChanges>),
    notes_in: (ComWrapper<Notes>, ComPtr<IEventList>),
    notes_out: (ComWrapper<Notes>, ComPtr<IEventList>),
    context: ProcessContext,
    rate: f32,
    promised: usize,
    mode: i32,
    // Switched on, and processing.
    active: bool,
    going: bool,
    asked: (ComWrapper<Asked>, ComPtr<IComponentHandler>),
}

fn create<I: Interface>(factory: &ComPtr<IPluginFactory>, class: [u32; 4]) -> ComPtr<I> {
    let cid = class_id(class);
    let mut obj = std::ptr::null_mut();
    let rc = unsafe {
        factory.createInstance(cid.as_ptr().cast(), FUnknown::IID.as_ptr().cast(), &mut obj)
    };
    assert_eq!(rc, kResultOk, "the factory makes the class");
    let unknown = unsafe { ComPtr::from_raw(obj as *mut FUnknown) }.expect("an object");
    unknown.cast::<I>().expect("the interface")
}

// The far end of a connection, which keeps the scope it is offered.
struct Ear(RefCell<Option<Arc<kit::Scope>>>);

impl Class for Ear {
    type Interfaces = (IConnectionPoint,);
}

impl IConnectionPointTrait for Ear {
    unsafe fn connect(&self, _other: *mut IConnectionPoint) -> tresult {
        kResultOk
    }

    unsafe fn disconnect(&self, _other: *mut IConnectionPoint) -> tresult {
        kResultOk
    }

    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        let taken = crate::connect::accept(message);
        let rc = if taken.is_some() {
            kResultOk
        } else {
            kResultFalse
        };
        *self.0.borrow_mut() = taken;
        rc
    }
}

// A channel's attributes as a host hands them over: its name, which of
// its channels it is and in what colour where it says, and nothing else
// asked for.
struct Channel(
    Vec<(IAttributeList_::AttrID, Vec<TChar>)>,
    Vec<(IAttributeList_::AttrID, int64)>,
);

fn words(text: &str) -> Vec<TChar> {
    text.encode_utf16().collect()
}

impl Class for Channel {
    type Interfaces = (IAttributeList,);
}

impl IAttributeListTrait for Channel {
    unsafe fn setInt(&self, _id: IAttributeList_::AttrID, _value: int64) -> tresult {
        kResultFalse
    }

    unsafe fn getInt(&self, id: IAttributeList_::AttrID, value: *mut int64) -> tresult {
        let asked = unsafe { std::ffi::CStr::from_ptr(id) };
        let named = |id: IAttributeList_::AttrID| unsafe { std::ffi::CStr::from_ptr(id) };
        let found = self.1.iter().find(|(id, _)| named(*id) == asked);
        let (Some((_, at)), Some(value)) = (found, unsafe { value.as_mut() }) else {
            return kResultFalse;
        };
        *value = *at;
        kResultOk
    }

    unsafe fn setFloat(&self, _id: IAttributeList_::AttrID, _value: f64) -> tresult {
        kResultFalse
    }

    unsafe fn getFloat(&self, _id: IAttributeList_::AttrID, _value: *mut f64) -> tresult {
        kResultFalse
    }

    unsafe fn setString(&self, _id: IAttributeList_::AttrID, _string: *const TChar) -> tresult {
        kResultFalse
    }

    unsafe fn getString(
        &self,
        id: IAttributeList_::AttrID,
        string: *mut TChar,
        size: uint32,
    ) -> tresult {
        let asked = unsafe { std::ffi::CStr::from_ptr(id) };
        let named = |id: IAttributeList_::AttrID| unsafe { std::ffi::CStr::from_ptr(id) };
        let room = size as usize / size_of::<TChar>();
        let found = self.0.iter().find(|(id, _)| named(*id) == asked);
        let Some((_, text)) = found.filter(|_| !string.is_null() && room > 0) else {
            return kResultFalse;
        };
        let take = text.len().min(room - 1);
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), string, take);
            *string.add(take) = 0;
        }
        kResultOk
    }

    unsafe fn setBinary(
        &self,
        _id: IAttributeList_::AttrID,
        _data: *const c_void,
        _size: uint32,
    ) -> tresult {
        kResultFalse
    }

    unsafe fn getBinary(
        &self,
        _id: IAttributeList_::AttrID,
        _data: *mut *const c_void,
        _size: *mut uint32,
    ) -> tresult {
        kResultFalse
    }
}

impl Host {
    /// As a host does when the plugin's channel is named or renamed.
    /// Whether the plugin listens for it at all.
    pub fn name_track(&self, name: &str) -> bool {
        self.place_track(name, None)
    }

    /// The same, saying which of the host's channels it is, from one.
    pub fn place_track(&self, name: &str, at: Option<i64>) -> bool {
        let at = at.map(|at| (ChannelContext::kChannelIndexKey, at));
        self.tell_channel(name, at.into_iter().collect())
    }

    /// The same, saying what colour the host has it in, as 0xAARRGGBB.
    pub fn colour_track(&self, name: &str, colour: i64) -> bool {
        self.tell_channel(name, vec![(ChannelContext::kChannelColorKey, colour)])
    }

    fn tell_channel(&self, name: &str, numbers: Vec<(IAttributeList_::AttrID, int64)>) -> bool {
        let Some(listener) = self.controller.cast::<ChannelContext::IInfoListener>() else {
            return false;
        };
        let channel = ComWrapper::new(Channel(
            vec![(ChannelContext::kChannelNameKey, words(name))],
            numbers,
        ));
        let list = channel.to_com_ptr::<IAttributeList>().expect("a list");
        unsafe { listener.setChannelContextInfos(list.as_ptr()) == kResultOk }
    }

    /// Loads plugin `P` at `rate`, promised blocks of at most `block`.
    pub fn load<P: Plugin>(rate: f32, block: usize) -> Self {
        Self::load_promised::<P>(rate, block, block)
    }

    /// The same in a host that goes by `name`.
    pub fn load_in<P: Plugin>(name: &'static str, rate: f32, block: usize) -> Self {
        Self::load_as::<P>(Some(name), rate, block, block)
    }

    /// Loads plugin `P` promised blocks of at most `promised`, with
    /// room to hand it up to `block` all the same, as some hosts do.
    pub fn load_promised<P: Plugin>(rate: f32, promised: usize, block: usize) -> Self {
        Self::load_as::<P>(None, rate, promised, block)
    }

    fn load_as<P: Plugin>(
        name: Option<&'static str>,
        rate: f32,
        promised: usize,
        block: usize,
    ) -> Self {
        let mut host = Self::make::<P>(name, rate, promised, block);
        host.set_up(
            ProcessModes_::kRealtime as i32,
            SymbolicSampleSizes_::kSample32 as i32,
        );
        host
    }

    /// Makes plugin `P` and introduces its halves to each other, and
    /// asks nothing more of it: `ask` does the rest.
    pub fn made<P: Plugin>() -> Self {
        Self::make::<P>(None, 48_000.0, 0, 0)
    }

    // One that goes by no name says nothing of itself at all.
    fn make<P: Plugin>(
        name: Option<&'static str>,
        rate: f32,
        promised: usize,
        block: usize,
    ) -> Self {
        kit::send::alone();
        let spec = Spec::of::<P>();
        let factory = ComWrapper::new(Factory::of(vec![crate::listed::<P>()]))
            .to_com_ptr::<IPluginFactory>()
            .expect("factory");
        let component: ComPtr<IComponent> = create(&factory, spec.info.vst3_processor);
        let controller: ComPtr<IEditController> = create(&factory, spec.info.vst3_controller);
        let proc = component.cast::<IAudioProcessor>().expect("a processor");

        let named = name.and_then(|name| ComWrapper::new(Name(name)).to_com_ptr::<FUnknown>());
        let host = named.map_or(std::ptr::null_mut(), |named| named.into_raw());
        unsafe {
            assert_eq!(component.initialize(host), kResultOk);
            drop(ComPtr::from_raw(host));
            assert_eq!(controller.initialize(std::ptr::null_mut()), kResultOk);
            // As a host does: each half is introduced to the other.
            let ends = (
                component.cast::<IConnectionPoint>(),
                controller.cast::<IConnectionPoint>(),
            );
            if let (Some(from), Some(to)) = ends {
                assert_eq!(from.connect(to.as_ptr()), kResultOk);
                assert_eq!(to.connect(from.as_ptr()), kResultOk);
            }
        }
        let asked = ComWrapper::new(Asked(RefCell::default()));
        let asked = (asked.clone(), asked.to_com_ptr().expect("a handler"));
        unsafe {
            assert_eq!(controller.setComponentHandler(asked.1.as_ptr()), kResultOk);
        }

        let buffers = |n: u32| -> Vec<Vec<f32>> { (0..n).map(|_| vec![0.0; block]).collect() };
        let mut input = buffers(spec.info.audio_in);
        let mut output = buffers(spec.info.audio_out);
        let mut key = buffers(spec.key_in * spec.keys);
        let key_ptrs = key.iter_mut().map(|b| b.as_mut_ptr()).collect();
        let in_ptrs = input.iter_mut().map(|b| b.as_mut_ptr()).collect();
        let out_ptrs = output.iter_mut().map(|b| b.as_mut_ptr()).collect();
        let changes = || {
            let changes = ComWrapper::new(Changes::new());
            let ptr = changes.to_com_ptr().expect("changes");
            (changes, ptr)
        };
        let notes = || {
            let notes = ComWrapper::new(Notes(RefCell::new(Vec::with_capacity(kit::EVENTS))));
            let ptr = notes.to_com_ptr().expect("notes");
            (notes, ptr)
        };
        let mut context: ProcessContext = unsafe { std::mem::zeroed() };
        context.sampleRate = rate as f64;
        Self {
            spec,
            component,
            proc,
            controller,
            input,
            output,
            key,
            key_ptrs,
            in_ptrs,
            out_ptrs,
            changes_in: changes(),
            changes_out: changes(),
            notes_in: notes(),
            notes_out: notes(),
            context,
            rate,
            promised,
            mode: ProcessModes_::kRealtime as i32,
            active: false,
            going: false,
            asked,
        }
    }

    /// Opens the editor in a hidden window, drags it to `drag` and
    /// shuts it: the size it asked to be opened at.
    #[cfg(windows)]
    pub fn open_window(&self, drag: Option<(u32, u32)>) -> (u32, u32) {
        let window = kit_webui::testing::HostWindow::open();
        let mut asked: ViewRect = unsafe { std::mem::zeroed() };
        unsafe {
            let view = self.controller.createView(c"editor".as_ptr());
            let view = ComPtr::from_raw(view).expect("an editor");
            assert_eq!(view.getSize(&mut asked), kResultOk);
            assert_eq!(view.attached(window.hwnd(), c"HWND".as_ptr()), kResultOk);
            if let Some((w, h)) = drag {
                let mut to = asked;
                (to.right, to.bottom) = (w as i32, h as i32);
                assert_eq!(view.onSize(&mut to), kResultOk);
            }
            assert_eq!(view.removed(), kResultOk);
        }
        (asked.right as u32, asked.bottom as u32)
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
    pub fn set(&self, id: u32, norm: f64) {
        let queue = self.changes_in.0.take(id).expect("room for a change");
        queue.0.point.set(Some(norm));
    }

    /// A controller, a channel's pressure or a pitch bend played to
    /// the plugin, as a host hands one to a VST3: it asks which
    /// parameter stands in for it and moves that, at the message's
    /// sample. `false` if the plugin has no parameter for it.
    pub fn play(&self, midi: Midi) -> bool {
        let [status, a, b] = midi.data;
        let (kind, norm) = match status & 0xF0 {
            0xB0 => (i16::from(a), f64::from(b) / 127.0),
            0xD0 => (128, f64::from(a) / 127.0),
            0xE0 => (129, f64::from(u16::from(b) << 7 | u16::from(a)) / 16383.0),
            _ => return false,
        };
        let mapping = self
            .controller
            .cast::<IMidiMapping>()
            .expect("a MIDI mapping");
        let channel = i16::from(status & 0x0F);
        let mut id = 0;
        if unsafe { mapping.getMidiControllerAssignment(0, channel, kind, &mut id) } != kResultTrue
        {
            return false;
        }
        let queue = self.changes_in.0.take(id).expect("room for a change");
        queue.0.point.set(Some(norm));
        queue.0.offset.set(midi.offset as i32);
        true
    }

    /// The scale of the song for the next block, as a host's chord
    /// track sends one: the root as a note, and the notes above it.
    pub fn send_scale(&self, root: i16, steps: u16) {
        let mut ev: Event = unsafe { std::mem::zeroed() };
        ev.r#type = Event_::EventTypes_::kScaleEvent as u16;
        ev.__field0.scale = ScaleEvent {
            root,
            mask: steps as i16,
            textLen: 0,
            text: std::ptr::null(),
        };
        self.notes_in.0.0.borrow_mut().push(ev);
    }

    /// A note or controller for the next block.
    pub fn send(&self, midi: Midi) {
        if let Some(ev) = crate::events::to_event(midi) {
            self.notes_in.0.0.borrow_mut().push(ev);
        }
    }

    /// Plays `frames` of `input` into `output`. No allocation.
    pub fn block(&mut self, frames: usize) {
        let bus = |ptrs: &mut [*mut f32]| AudioBusBuffers {
            numChannels: ptrs.len() as i32,
            silenceFlags: 0,
            __field0: AudioBusBuffers__type0 {
                channelBuffers32: ptrs.as_mut_ptr(),
            },
        };
        // The input, then each sidechain the plugin has.
        let width = (self.spec.key_in as usize).max(1);
        let mut inputs = vec![bus(&mut self.in_ptrs)];
        inputs.extend(self.key_ptrs.chunks_mut(width).map(bus));
        let given = i32::from(!self.in_ptrs.is_empty()) + inputs.len() as i32 - 1;
        let mut output = AudioBusBuffers {
            numChannels: self.out_ptrs.len() as i32,
            silenceFlags: 0,
            __field0: AudioBusBuffers__type0 {
                channelBuffers32: self.out_ptrs.as_mut_ptr(),
            },
        };
        self.changes_out.0.used.set(0);
        self.notes_out.0.0.borrow_mut().clear();
        let mut data = ProcessData {
            processMode: self.mode,
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            numSamples: frames as i32,
            numInputs: given,
            numOutputs: 1,
            inputs: inputs.as_mut_ptr(),
            outputs: &mut output,
            inputParameterChanges: self.changes_in.1.as_ptr(),
            outputParameterChanges: self.changes_out.1.as_ptr(),
            inputEvents: self.notes_in.1.as_ptr(),
            outputEvents: self.notes_out.1.as_ptr(),
            processContext: &mut self.context,
        };
        assert_eq!(unsafe { self.proc.process(&mut data) }, kResultOk);
        self.changes_in.0.used.set(0);
        self.notes_in.0.0.borrow_mut().clear();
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

    /// As a host working in doubles does: asks whether the plugin
    /// takes them, sets it up for them, and plays all of `input` in
    /// blocks of `block`. Then sets it up for singles again.
    /// Allocates.
    pub fn render_fine(
        &mut self,
        input: &[Vec<f64>],
        frames: usize,
        block: usize,
    ) -> Vec<Vec<f64>> {
        let fine = SymbolicSampleSizes_::kSample64 as i32;
        assert_eq!(unsafe { self.proc.canProcessSampleSize(fine) }, kResultTrue);
        self.set_up(ProcessModes_::kRealtime as i32, fine);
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
            let bus = |ptrs: &mut [*mut f64]| AudioBusBuffers {
                numChannels: ptrs.len() as i32,
                silenceFlags: 0,
                __field0: AudioBusBuffers__type0 {
                    channelBuffers64: ptrs.as_mut_ptr(),
                },
            };
            let width = (self.spec.key_in as usize).max(1);
            let mut inputs = vec![bus(&mut in_ptrs)];
            inputs.extend(key_ptrs.chunks_mut(width).map(bus));
            let given = i32::from(!in_ptrs.is_empty()) + inputs.len() as i32 - 1;
            let mut output = bus(&mut out_ptrs);
            self.changes_out.0.used.set(0);
            self.notes_out.0.0.borrow_mut().clear();
            let mut data = ProcessData {
                processMode: ProcessModes_::kRealtime as i32,
                symbolicSampleSize: fine,
                numSamples: n as i32,
                numInputs: given,
                numOutputs: 1,
                inputs: inputs.as_mut_ptr(),
                outputs: &mut output,
                inputParameterChanges: self.changes_in.1.as_ptr(),
                outputParameterChanges: self.changes_out.1.as_ptr(),
                inputEvents: self.notes_in.1.as_ptr(),
                outputEvents: self.notes_out.1.as_ptr(),
                processContext: &mut self.context,
            };
            assert_eq!(unsafe { self.proc.process(&mut data) }, kResultOk);
            self.changes_in.0.used.set(0);
            self.notes_in.0.0.borrow_mut().clear();
            for (ch, buf) in outs.iter().enumerate() {
                out[ch].extend_from_slice(&buf[..n]);
            }
            start += n;
        }
        self.set_up_again();
        out
    }

    /// As a host does when a person changes the size of its blocks.
    pub fn set_up_again(&mut self) {
        self.set_up(
            ProcessModes_::kRealtime as i32,
            SymbolicSampleSizes_::kSample32 as i32,
        );
    }

    // Stops, says how it will be run, and starts again.
    fn set_up(&mut self, mode: i32, size: i32) {
        let mut setup = ProcessSetup {
            processMode: mode,
            symbolicSampleSize: size,
            maxSamplesPerBlock: self.promised as i32,
            sampleRate: self.rate as f64,
        };
        self.process(false);
        self.activate(false);
        self.mode = mode;
        assert_eq!(unsafe { self.proc.setupProcessing(&mut setup) }, kResultOk);
        self.activate(true);
        self.process(true);
    }

    fn activate(&mut self, on: bool) {
        if std::mem::replace(&mut self.active, on) != on {
            let rc = unsafe { self.component.setActive(on.into()) };
            assert_eq!(rc, kResultOk);
        }
    }

    fn process(&mut self, on: bool) {
        if std::mem::replace(&mut self.going, on) != on {
            let rc = unsafe { self.proc.setProcessing(on.into()) };
            assert_eq!(rc, kResultOk);
        }
    }

    /// Asks what a host was once written down as asking, here of this
    /// plugin (`kit::Record`). What a CLAP's host says otherwise is
    /// said as the format has it. Blocks, saving and loading are for
    /// whoever has the sound and the bytes.
    pub fn ask(&mut self, called: &kit::Called) {
        let [a, b, c, d] = called.numbers;
        let on = a != 0.0;
        match called.call {
            kit::Call::Setup => {
                let mut setup = ProcessSetup {
                    processMode: c as i32,
                    symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
                    maxSamplesPerBlock: b as i32,
                    sampleRate: a,
                };
                self.has_room(b as usize);
                (self.rate, self.promised, self.mode) = (a as f32, b as usize, c as i32);
                self.context.sampleRate = a;
                assert_eq!(unsafe { self.proc.setupProcessing(&mut setup) }, kResultOk);
            }
            kit::Call::Active => self.activate(on),
            kit::Call::Processing => {
                // A CLAP is on from when it is set up.
                if on {
                    self.activate(true);
                }
                self.process(on);
            }
            kit::Call::Reset => {
                self.process(false);
                self.process(true);
            }
            kit::Call::Arrange => self.arrange(),
            kit::Call::Bus => {
                let [media, dir, index] = [a, b, c].map(|n| n as i32);
                let state = TBool::from(d != 0.0);
                unsafe { self.component.activateBus(media, dir, index, state) };
            }
            kit::Call::Flush => self.block(0),
            kit::Call::Latency => _ = self.latency(),
            kit::Call::Disconnect if !called.shown => self.part(),
            _ => {}
        }
    }

    // As many channels everywhere as it says it has: a host that says
    // so is agreed with.
    fn arrange(&self) {
        let is = |dir: BusDirections| -> Vec<SpeakerArrangement> {
            let audio = MediaTypes_::kAudio as i32;
            let count = unsafe { self.component.getBusCount(audio, dir as i32) };
            let of = |index: i32| {
                let mut arr = 0;
                unsafe { self.proc.getBusArrangement(dir as i32, index, &mut arr) };
                arr
            };
            (0..count).map(of).collect()
        };
        let mut ins = is(BusDirections_::kInput);
        let mut outs = is(BusDirections_::kOutput);
        let rc = unsafe {
            self.proc.setBusArrangements(
                ins.as_mut_ptr(),
                ins.len() as i32,
                outs.as_mut_ptr(),
                outs.len() as i32,
            )
        };
        assert_eq!(rc, kResultTrue, "it takes what it says it has");
    }

    fn part(&self) {
        let ends = (
            self.component.cast::<IConnectionPoint>(),
            self.controller.cast::<IConnectionPoint>(),
        );
        if let (Some(from), Some(to)) = ends {
            unsafe {
                from.disconnect(to.as_ptr());
                to.disconnect(from.as_ptr());
            }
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

    /// Hands what was saved to the half with the sound, or to the half
    /// with the editor.
    pub fn restore_half(&self, bytes: &[u8], shown: bool) -> bool {
        let stream = ComWrapper::new(Stream::of(bytes, Manner::PLAIN));
        let stream = stream.to_com_ptr::<IBStream>().expect("stream");
        let rc = match shown {
            true => unsafe { self.controller.setComponentState(stream.as_ptr()) },
            false => unsafe { self.component.setState(stream.as_ptr()) },
        };
        rc == kResultOk
    }

    /// What the controller says the setting with `id` is, from 0 to 1.
    pub fn value(&self, id: u32) -> f64 {
        unsafe { self.controller.getParamNormalized(id) }
    }

    /// What the processor offers whoever the host connects it to, as
    /// the editor has it.
    pub fn scope(&self) -> Arc<kit::Scope> {
        let ear = ComWrapper::new(Ear(RefCell::default()));
        let end = ear.to_com_ptr::<IConnectionPoint>().expect("an end");
        let from = self.component.cast::<IConnectionPoint>().expect("another");
        assert_eq!(unsafe { from.connect(end.as_ptr()) }, kResultOk);
        ear.0.take().expect("a scope")
    }

    /// The meters the last block reported, as (host id, value).
    pub fn reported(&self) -> Vec<(u32, f64)> {
        let changes = &self.changes_out.0;
        changes.queues[..changes.used.get()]
            .iter()
            .filter_map(|(q, _)| Some((q.id.get(), q.point.get()?)))
            .collect()
    }

    /// The MIDI the last block sent, as VST3 event types and offsets.
    pub fn sent(&self) -> Vec<(u16, i32)> {
        let notes = self.notes_out.0.0.borrow();
        notes.iter().map(|e| (e.r#type, e.sampleOffset)).collect()
    }

    /// The notes the last block sent, and pressure on them, as MIDI.
    pub fn sent_notes(&self) -> Vec<Midi> {
        let notes = self.notes_out.0.0.borrow();
        notes.iter().filter_map(crate::events::from_event).collect()
    }

    /// The controllers, pressure and bend the last block sent, each as
    /// its offset, channel, VST3's number for it and its two values.
    pub fn sent_played(&self) -> Vec<(i32, i8, u8, i8, i8)> {
        let events = self.notes_out.0.0.borrow();
        let legacy = Event_::EventTypes_::kLegacyMIDICCOutEvent as u16;
        events
            .iter()
            .filter(|e| e.r#type == legacy)
            .map(|e| {
                let cc = unsafe { e.__field0.midiCCOut };
                (
                    e.sampleOffset,
                    cc.channel,
                    cc.controlNumber,
                    cc.value,
                    cc.value2,
                )
            })
            .collect()
    }

    /// What the host would save with a project.
    pub fn save(&self) -> Vec<u8> {
        self.save_through(Manner::PLAIN)
    }

    /// The same through a stream of another manner.
    pub fn save_through(&self, manner: Manner) -> Vec<u8> {
        let stream = ComWrapper::new(Stream::of(&[], manner));
        let ptr = stream.to_com_ptr::<IBStream>().expect("stream");
        assert_eq!(unsafe { self.component.getState(ptr.as_ptr()) }, kResultOk);
        stream.0.borrow().0.clone()
    }

    /// What a host that says what it saves would be given: what kind
    /// of thing it is ("Project", "Default") and the file it is for.
    pub fn save_said(&self, kind: Option<&str>, path: &str) -> Vec<u8> {
        let mut said = vec![(PresetAttributes::kFilePathStringType, words(path))];
        said.extend(kind.map(|kind| (PresetAttributes::kStateType, words(kind))));
        let list = ComWrapper::new(Channel(said, Vec::new()));
        let stream = ComWrapper::new(Said {
            stream: Stream::of(&[], Manner::PLAIN),
            list: list.to_com_ptr::<IAttributeList>().expect("a list"),
        });
        let ptr = stream.to_com_ptr::<IBStream>().expect("stream");
        assert_eq!(unsafe { self.component.getState(ptr.as_ptr()) }, kResultOk);
        stream.stream.0.borrow().0.clone()
    }

    /// Loads saved state into both sides, as a host does.
    pub fn restore(&self, bytes: &[u8]) -> bool {
        self.restore_through(bytes, Manner::PLAIN)
    }

    /// The same through streams of another manner.
    pub fn restore_through(&self, bytes: &[u8], manner: Manner) -> bool {
        let stream = |bytes: &[u8]| {
            ComWrapper::new(Stream::of(bytes, manner))
                .to_com_ptr::<IBStream>()
                .expect("stream")
        };
        let loaded = unsafe { self.component.setState(stream(bytes).as_ptr()) } == kResultOk;
        let mirrored =
            unsafe { self.controller.setComponentState(stream(bytes).as_ptr()) } == kResultOk;
        loaded && mirrored
    }

    /// As a host does before it renders to a file, or goes back to
    /// playing: stops, says which, and starts again.
    pub fn offline(&mut self, on: bool) {
        let mode = match on {
            true => ProcessModes_::kOffline,
            false => ProcessModes_::kRealtime,
        };
        self.set_up(mode as i32, SymbolicSampleSizes_::kSample32 as i32);
    }

    pub fn latency(&self) -> u32 {
        unsafe { self.proc.getLatencySamples() }
    }

    /// As a host does with automation it plays: the controller is
    /// told of the value as well, on the host's own thread.
    pub fn tell_controller(&self, id: u32, norm: f64) {
        unsafe { self.controller.setParamNormalized(id, norm) };
    }

    /// As the editor does with a control that is moved: what the page
    /// says, by way of the controller, with the host told. The host
    /// here passes nothing on until `set` says it does.
    pub fn edit(&self, id: u32, norm: f64) {
        self.edit_unanswered(id, norm);
        self.tell_controller(id, norm);
    }

    /// The same in a host that says nothing back of it, which many do
    /// not.
    pub fn edit_unanswered(&self, id: u32, norm: f64) {
        let id_of = |index: &i32| {
            let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
            unsafe { self.controller.getParameterInfo(*index, &mut info) };
            info.id
        };
        let count = unsafe { self.controller.getParameterCount() };
        let index = (0..count).find(|index| id_of(index) == id).expect("an id");
        let link = Rc::new(RefCell::new(Some(self.scope())));
        crate::controller::edited(&link, index as usize, norm);
    }

    /// How many times the plugin has asked to be started again for a
    /// new latency.
    pub fn restarts_asked(&self) -> usize {
        let wanted = RestartFlags_::kLatencyChanged;
        self.asked
            .0
            .0
            .borrow()
            .iter()
            .filter(|flags| **flags & wanted != 0)
            .count()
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
        unsafe {
            self.controller.terminate();
            self.component.terminate();
        }
    }
}

/// What a host is told a library of these plugins holds, class by
/// class: its name, its category, and its id. Each is made on the
/// way, as a host would make it, and plugins that share a controller
/// are held to sharing their settings and meters, since one
/// controller answers for them all.
pub fn classes_of(list: Vec<crate::Listed>) -> Vec<(String, String, [u32; 4])> {
    for (i, one) in list.iter().enumerate() {
        for other in &list[i + 1..] {
            let (a, b) = (&one.spec, &other.spec);
            assert_ne!(
                a.info.vst3_processor, b.info.vst3_processor,
                "{} and {} have one audio class id between them",
                a.info.name, b.info.name
            );
            if a.info.vst3_controller == b.info.vst3_controller {
                let ids = |spec: &Spec| spec.rows().map(|p| p.id).collect::<Vec<_>>();
                assert_eq!(
                    ids(a),
                    ids(b),
                    "{} and {} share a controller and not their settings",
                    a.info.name,
                    b.info.name
                );
            }
        }
    }
    let ids: Vec<[u32; 4]> = list
        .iter()
        .flat_map(|l| [l.spec.info.vst3_processor, l.spec.info.vst3_controller])
        .collect();
    let factory = ComWrapper::new(Factory::of(list))
        .to_com_ptr::<IPluginFactory>()
        .expect("factory");
    let text = |chars: &[std::ffi::c_char]| {
        let bytes: Vec<u8> = chars
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    (0..unsafe { factory.countClasses() })
        .map(|index| {
            let mut info: PClassInfo = unsafe { std::mem::zeroed() };
            assert_eq!(unsafe { factory.getClassInfo(index, &mut info) }, kResultOk);
            let id = *ids
                .iter()
                .find(|id| class_id(**id) == info.cid)
                .expect("a class is one of the plugins' own");
            let _made: ComPtr<FUnknown> = create(&factory, id);
            (text(&info.name), text(&info.category), id)
        })
        .collect()
}

/// What every plugin must get right as a VST3, whatever it does: the
/// factory describes it, its parameters are the spec's, and its state
/// survives a save and a load. Panics with what is wrong.
pub fn conforms<P: Plugin>() {
    let mut host = Host::load::<P>(48_000.0, 256);
    let spec = host.spec;

    // The input, and after it a sidechain marked as one.
    let audio = MediaTypes_::kAudio as MediaType;
    let into = BusDirections_::kInput as BusDirection;
    let wanted = i32::from(spec.info.audio_in > 0) + spec.keys as i32;
    assert_eq!(unsafe { host.component.getBusCount(audio, into) }, wanted);
    if spec.info.audio_in > 0 {
        let mut bus: BusInfo = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { host.component.getBusInfo(audio, into, 0, &mut bus) },
            kResultOk
        );
        // An instrument sits on no channel of its own to be handed
        // one: a host only offers to route a sidechain to it.
        let kind = match spec.info.role {
            Role::Instrument => BusTypes_::kAux,
            Role::Effect => BusTypes_::kMain,
        };
        assert_eq!(bus.busType, kind as BusType, "what the input is told as");
    }
    for index in 1..=spec.keys as i32 {
        let mut bus: BusInfo = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { host.component.getBusInfo(audio, into, index, &mut bus) },
            kResultOk
        );
        assert_eq!(bus.busType, BusTypes_::kAux as BusType, "a sidechain");
        assert_eq!(bus.channelCount as u32, spec.key_in);
        assert_eq!(bus.flags, 0, "off until the host routes something to it");
    }

    let count = unsafe { host.controller.getParameterCount() } as usize;
    let takes_midi = spec.info.midi_in;
    let played = if takes_midi { 16 * 130 } else { 0 };
    assert_eq!(
        count,
        spec.total() + 128 + played,
        "every setting and meter, a stand-in for each MIDI controller, and for a \
         plugin that takes MIDI one for each thing played on each channel"
    );
    // The stand-ins: hidden, never automated, no setting's id, and
    // where the mapping sends what is played.
    let mapping = host
        .controller
        .cast::<IMidiMapping>()
        .expect("a MIDI mapping");
    let stand_ins: std::collections::HashMap<u32, i32> = (spec.total()..count)
        .map(|at| {
            let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
            let rc = unsafe { host.controller.getParameterInfo(at as i32, &mut info) };
            assert_eq!(rc, kResultOk, "parameter {at}");
            assert!(spec.index_of(info.id).is_none(), "{at} is no setting's id");
            (info.id, info.flags)
        })
        .collect();
    assert_eq!(stand_ins.len(), 128 + played, "each has an id of its own");
    for flags in stand_ins.values() {
        use ParameterInfo_::ParameterFlags_::{kCanAutomate, kIsHidden};
        assert_ne!(flags & kIsHidden as i32, 0, "a stand-in is hidden");
        assert_eq!(flags & kCanAutomate as i32, 0, "and not automated");
    }
    let mapped = |channel: i16, kind: i16| {
        let mut id = 0;
        let rc = unsafe { mapping.getMidiControllerAssignment(0, channel, kind, &mut id) };
        (rc == kResultTrue).then_some(id)
    };
    for kind in [0_i16, 74, 127] {
        for channel in [0_i16, 9, 15] {
            let id = mapped(channel, kind).expect("a controller is mapped");
            assert!(stand_ins.contains_key(&id), "CC {kind} to a stand-in");
            // Only a plugin that takes MIDI is told the channel.
            let same = mapped(0, kind) == Some(id);
            assert_eq!(same, !takes_midi || channel == 0, "CC {kind}");
        }
    }
    // Pressure and bend, VST3's 128 and 129: for a plugin that takes
    // MIDI, and nothing past them for anyone.
    for kind in [128_i16, 129] {
        let id = mapped(3, kind);
        assert_eq!(id.is_some(), takes_midi, "{kind}");
        assert!(id.is_none_or(|id| stand_ins.contains_key(&id)));
    }
    assert_eq!(mapped(0, 130), None);
    // A channel there is not: nothing to hand a plugin that takes
    // MIDI, and of no account to one that does not.
    assert_eq!(mapped(16, 1).is_some(), !takes_midi);
    assert_eq!(mapped(0, -1), None);
    for (i, p) in spec.rows().enumerate() {
        let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
        let rc = unsafe { host.controller.getParameterInfo(i as i32, &mut info) };
        assert_eq!(rc, kResultOk, "{}", p.key);
        assert_eq!(info.id, p.id, "{}", p.key);
        let title = unsafe { crate::strings::read_wstring(info.title.as_ptr()) };
        assert_eq!(title.as_deref(), Some(p.title));
        let read_only = info.flags & ParameterInfo_::ParameterFlags_::kIsReadOnly as i32 != 0;
        assert_eq!(read_only, p.read_only(), "{}", p.key);
    }
    its_groups_are_told(&host, &spec);

    // Every setting moved, saved, and read back by a fresh instance.
    let moved: Vec<f64> = spec
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| p.normalized(p.plain(0.15 + 0.7 * (i as f64 * 0.37).fract())))
        .collect();
    for (p, &v) in spec.params.iter().zip(&moved) {
        host.set(p.id, v);
    }
    host.block(64);
    let saved = host.save();
    let fresh = Host::load::<P>(48_000.0, 256);
    assert!(fresh.restore(&saved), "a saved state loads");
    assert_eq!(fresh.save(), saved, "and saves the same again");
    for (p, &v) in spec.params.iter().zip(&moved) {
        let got = unsafe { fresh.controller.getParamNormalized(p.id) };
        assert!((got - v).abs() < 1e-9, "{}: {got} for {v}", p.key);
    }
    assert!(!fresh.restore(b"not a state"), "junk is refused");
}

// Every setting and meter is in the group the editor has it in, by
// name, for a host that lists them as a tree.
fn its_groups_are_told(host: &Host, spec: &Spec) {
    let units = host.controller.cast::<IUnitInfo>().expect("its groups");
    let count = unsafe { units.getUnitCount() };
    let told: Vec<(i32, i32, String)> = (0..count)
        .map(|at| {
            let mut info: UnitInfo = unsafe { std::mem::zeroed() };
            assert_eq!(unsafe { units.getUnitInfo(at, &mut info) }, kResultOk);
            assert_eq!(info.programListId, kNoProgramListId, "no programs");
            let name = unsafe { crate::strings::read_wstring(info.name.as_ptr()) };
            (info.id, info.parentUnitId, name.expect("a name"))
        })
        .collect();
    let mut past: UnitInfo = unsafe { std::mem::zeroed() };
    for at in [-1, count] {
        assert_ne!(unsafe { units.getUnitInfo(at, &mut past) }, kResultOk);
    }
    // The first is the plugin itself, and the rest are in it.
    let (first, groups) = told.split_first().expect("the plugin itself");
    let whole = (kRootUnitId, kNoParentUnitId, spec.info.name.to_string());
    assert_eq!(*first, whole);
    // Each after the one it is in, and by a path of its own.
    let mut paths = std::collections::HashMap::from([(kRootUnitId, String::new())]);
    let mut order = Vec::new();
    for (id, parent, name) in groups {
        assert!(*id > 0 && !name.is_empty() && !name.contains('/'), "{name}");
        let above = paths.get(parent).expect("the one it is in, before it");
        let path = format!("{above}/{name}")
            .trim_start_matches('/')
            .to_string();
        order.push(path.clone());
        let same = paths.insert(*id, path);
        assert_eq!(same, None, "{name} has an id of its own");
    }
    let mut wanted: Vec<String> = Vec::new();
    for (at, p) in spec.rows().enumerate() {
        let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
        unsafe { host.controller.getParameterInfo(at as i32, &mut info) };
        assert_eq!(paths.get(&info.unitId), Some(&p.path()), "{}", p.key);
        let group = p.group.to_string();
        for path in [group, p.path()] {
            if !path.is_empty() && !wanted.contains(&path) {
                wanted.push(path);
            }
        }
    }
    assert_eq!(order, wanted, "in the order they come, and none empty");
}
