//! A VST3 made by hand that holds its host to the rules. Its two
//! halves are two objects that begin apart and never speak but by what
//! the host carries, it says no where it may, and it writes down the
//! order it is called in. None of ours would notice a host that got
//! these wrong.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::ffi::{CStr, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use vst3::Steinberg::Vst::ParameterInfo_::ParameterFlags_ as Flag;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComRef, ComWrapper, Interface, uid};

pub const SOUND: TUID = uid(0xAAAA_0001, 2, 3, 4);
pub const WORDS: TUID = uid(0xAAAA_0001, 2, 3, 5);
/// The first, as a host names it.
pub const CLASS: &str = "AAAA0001000000020000000300000004";

/// In dB, from -24 to 24, bent, in a group in a group.
pub const LEVEL: u32 = 70;
/// Four steps, and no units of its own.
pub const SHAPE: u32 = 20;
/// What it hears, which nobody may move.
pub const METER: u32 = 90;
/// What a modulation wheel moves.
pub const WHEEL: u32 = 10;
/// Where the half that plays begins, which the other does not say.
pub const BEGINS: f64 = 0.25;

/// What `Seen::takes` can be.
pub const NOTHING: i32 = 1;
pub const A_KEY: i32 = 2;

/// How far into a block, and to where.
pub type Points = Vec<(i32, f64)>;

/// What it was told, kept by the test as well as by the plugin.
#[derive(Default)]
pub struct Seen {
    pub calls: Mutex<Vec<&'static str>>,
    /// Each setting that moved in the last block, with its points.
    pub points: Mutex<Vec<(u32, Points)>>,
    /// The notes of it: what kind, which, how hard and when.
    pub notes: Mutex<Vec<(u16, i16, f32, i32)>>,
    pub context: Mutex<Option<ProcessContext>>,
    /// How it was last set up: the mode, the longest block, the rate.
    pub setup: Mutex<(i32, i32, f64)>,
    /// What it will say of its settings in the next block.
    pub says: Mutex<Vec<(u32, f64)>>,
    pub blocks: AtomicU32,
    pub gone: AtomicU32,
    pub tail: AtomicU32,
    /// How late it says it is. One that is late plays at a quarter.
    pub late: AtomicU32,
    /// Which of its halves will not start, 1 or 2.
    pub refuses: AtomicI32,
    /// Whether it will not play, though it was started.
    pub fails: AtomicBool,
    /// Whether it is one channel whatever it is asked to be.
    pub is_mono: AtomicBool,
    /// What its inputs are: a sound, nothing at all, or a sidechain and
    /// no more.
    pub takes: AtomicI32,
    /// The outputs it has after its first, by name and how many channels,
    /// each of which plays its own number.
    pub more: Mutex<Vec<(&'static str, i32)>>,
    /// Which outputs are switched on.
    pub on_outs: Mutex<BTreeSet<i32>>,
    pub has_no_editor: AtomicBool,
    /// Whether the half that plays told the other something.
    pub spoke: AtomicBool,
    pub track: Mutex<(String, i64)>,
    /// Its window, how large things are there, and how large it is.
    pub window: Mutex<(usize, f32)>,
    pub size: Mutex<(i32, i32)>,
    /// The half with the words, for a test to be a person at.
    pub handler: Mutex<Option<Handler>>,
    pub frame: Mutex<Option<ComPtr<IPlugFrame>>>,
}

pub struct Handler(pub ComPtr<IComponentHandler>);

// Every test keeps to one thread but for the block it plays.
unsafe impl Send for Seen {}
unsafe impl Sync for Seen {}

impl Seen {
    fn note(&self, what: &'static str) {
        self.calls.lock().unwrap().push(what);
    }

    pub fn order(&self) -> Vec<&'static str> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }

    /// Does to the host what its editor would.
    pub fn at_the_editor(&self, with: impl FnOnce(&ComPtr<IComponentHandler>)) {
        let handler = self.handler.lock().unwrap();
        with(&handler.as_ref().expect("it has been given a host").0);
    }

    /// Turns one setting, as a person does.
    pub fn turns(&self, id: u32, to: f64) {
        self.at_the_editor(|host| unsafe {
            assert_eq!(host.beginEdit(id), kResultOk);
            assert_eq!(host.performEdit(id, to / 2.0), kResultOk);
            assert_eq!(host.performEdit(id, to), kResultOk);
            assert_eq!(host.endEdit(id), kResultOk);
        });
    }
}

fn wide(text: &str, into: &mut [TChar]) {
    into.iter_mut()
        .zip(text.encode_utf16().chain([0]))
        .for_each(|(to, c)| *to = c);
}

fn narrow(text: &str, into: &mut [i8]) {
    into.iter_mut()
        .zip(text.bytes().chain([0]))
        .for_each(|(to, c)| *to = c as i8);
}

fn read_wide(from: &[TChar]) -> String {
    let long = from.iter().position(|c| *c == 0).expect("an end");
    String::from_utf16(&from[..long]).expect("whole letters")
}

pub struct Maker(pub Arc<Seen>);

impl Maker {
    pub fn made(seen: &Arc<Seen>) -> ComPtr<IPluginFactory> {
        let maker = ComWrapper::new(Self(seen.clone()));
        maker.to_com_ptr().unwrap()
    }
}

impl Class for Maker {
    type Interfaces = (IPluginFactory,);
}

impl IPluginFactoryTrait for Maker {
    unsafe fn getFactoryInfo(&self, _info: *mut PFactoryInfo) -> tresult {
        kResultFalse
    }

    unsafe fn countClasses(&self) -> i32 {
        2
    }

    unsafe fn getClassInfo(&self, index: i32, info: *mut PClassInfo) -> tresult {
        let info = unsafe { &mut *info };
        let one = [
            (SOUND, "Audio Module Class"),
            (WORDS, "Component Controller Class"),
        ];
        let (cid, kind) = one[index as usize];
        info.cid = cid;
        narrow(kind, &mut info.category);
        narrow("Awkward", &mut info.name);
        kResultOk
    }

    unsafe fn createInstance(
        &self,
        cid: FIDString,
        iid: FIDString,
        obj: *mut *mut c_void,
    ) -> tresult {
        let (cid, iid) = unsafe { (*(cid as *const TUID), *(iid as *const [u8; 16])) };
        let seen = self.0.clone();
        unsafe {
            *obj = if cid == SOUND && iid == IComponent::IID {
                let half = ComWrapper::new(Sound::new(seen));
                half.to_com_ptr::<IComponent>().unwrap().into_raw().cast()
            } else if cid == WORDS && iid == IEditController::IID {
                let half = ComWrapper::new(Words::new(seen));
                half.to_com_ptr::<IEditController>()
                    .unwrap()
                    .into_raw()
                    .cast()
            } else {
                return kNoInterface;
            };
        }
        kResultOk
    }
}

struct Sound {
    seen: Arc<Seen>,
    host: RefCell<Option<ComPtr<IHostApplication>>>,
    other: RefCell<Option<ComPtr<IConnectionPoint>>>,
    level: Cell<f64>,
    // Whether it is on, and whether blocks are coming.
    on: Cell<bool>,
    going: Cell<bool>,
}

impl Sound {
    fn new(seen: Arc<Seen>) -> Self {
        Self {
            seen,
            host: RefCell::default(),
            other: RefCell::default(),
            level: Cell::new(BEGINS),
            on: Cell::new(false),
            going: Cell::new(false),
        }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.seen.gone.fetch_add(1, Relaxed);
    }
}

impl Class for Sound {
    type Interfaces = (IComponent, IAudioProcessor, IConnectionPoint);
}

impl IPluginBaseTrait for Sound {
    unsafe fn initialize(&self, context: *mut FUnknown) -> tresult {
        self.seen.note("sound.initialize");
        let host = unsafe { ComRef::from_raw(context) }.expect("a host");
        *self.host.borrow_mut() = host.cast();
        match self.seen.refuses.load(Relaxed) == 1 {
            true => kResultFalse,
            false => kResultOk,
        }
    }

    unsafe fn terminate(&self) -> tresult {
        self.seen.note("sound.terminate");
        assert!(!self.on.get(), "it is still on");
        assert!(self.other.borrow().is_none(), "it is still connected");
        *self.host.borrow_mut() = None;
        kResultOk
    }
}

impl IComponentTrait for Sound {
    unsafe fn getControllerClassId(&self, id: *mut TUID) -> tresult {
        unsafe { *id = WORDS };
        kResultOk
    }

    unsafe fn setIoMode(&self, _mode: IoMode) -> tresult {
        kNotImplemented
    }

    unsafe fn getBusCount(&self, media: MediaType, way: BusDirection) -> i32 {
        let input = way as BusDirections == BusDirections_::kInput;
        match (media as MediaTypes, input) {
            (MediaTypes_::kAudio, true) => i32::from(self.seen.takes.load(Relaxed) != NOTHING),
            (MediaTypes_::kAudio, false) => 1 + self.seen.more.lock().unwrap().len() as i32,
            (_, true) => 1,
            _ => 0,
        }
    }

    unsafe fn getBusInfo(
        &self,
        media: MediaType,
        way: BusDirection,
        index: i32,
        info: *mut BusInfo,
    ) -> tresult {
        let info = unsafe { &mut *info };
        (info.mediaType, info.direction) = (media, way);
        let input = way as BusDirections == BusDirections_::kInput;
        if index > 0 {
            assert!(!input, "there is one");
            let (name, many) = self.seen.more.lock().unwrap()[index as usize - 1];
            wide(name, &mut info.name);
            (info.busType, info.channelCount) = (BusTypes_::kAux as BusType, many);
            return kResultOk;
        }
        wide(if input { "In" } else { "Main" }, &mut info.name);
        info.busType = match input && self.seen.takes.load(Relaxed) == A_KEY {
            true => BusTypes_::kAux as BusType,
            false => BusTypes_::kMain as BusType,
        };
        info.channelCount = if self.seen.is_mono.load(Relaxed) {
            1
        } else {
            2
        };
        kResultOk
    }

    unsafe fn getRoutingInfo(&self, _: *mut RoutingInfo, _: *mut RoutingInfo) -> tresult {
        kNotImplemented
    }

    unsafe fn activateBus(
        &self,
        media: MediaType,
        way: BusDirection,
        k: i32,
        on: TBool,
    ) -> tresult {
        assert!(!self.on.get(), "only while it is off");
        let sound = media as MediaTypes == MediaTypes_::kAudio;
        if sound && way as BusDirections == BusDirections_::kOutput {
            let mut outs = self.seen.on_outs.lock().unwrap();
            match on != 0 {
                true => outs.insert(k),
                false => outs.remove(&k),
            };
        }
        kResultOk
    }

    unsafe fn setActive(&self, on: TBool) -> tresult {
        self.seen.note(if on != 0 { "on" } else { "off" });
        assert!(self.on.replace(on != 0) != (on != 0), "it was already");
        assert!(!self.going.get());
        // Many have nothing to say of it.
        kNotImplemented
    }

    // A byte at a time.
    unsafe fn setState(&self, from: *mut IBStream) -> tresult {
        let from = unsafe { ComRef::from_raw(from) }.unwrap();
        let mut kept = [0u8; 8];
        for byte in &mut kept {
            let mut read = 0;
            unsafe { from.read((byte as *mut u8).cast(), 1, &mut read) };
            if read != 1 {
                return kResultFalse;
            }
        }
        self.level.set(f64::from_le_bytes(kept));
        kResultOk
    }

    unsafe fn getState(&self, to: *mut IBStream) -> tresult {
        let to = unsafe { ComRef::from_raw(to) }.unwrap();
        // It leaves room for the first half, and goes back to it.
        let mut kept = self.level.get().to_le_bytes();
        let (first, last) = kept.split_at_mut(4);
        let mut zero = [0u8; 4];
        let write = |bytes: &mut [u8]| {
            let mut wrote = 0;
            let long = bytes.len() as i32;
            unsafe { to.write(bytes.as_mut_ptr().cast(), long, &mut wrote) };
            assert_eq!(wrote, long);
        };
        write(&mut zero);
        write(last);
        let mut at = 0;
        unsafe {
            assert_eq!(to.tell(&mut at), kResultOk);
            assert_eq!(at, 8);
            to.seek(0, IBStream_::IStreamSeekMode_::kIBSeekSet as i32, &mut at);
            write(first);
            to.seek(0, IBStream_::IStreamSeekMode_::kIBSeekEnd as i32, &mut at);
        }
        assert_eq!(at, 8);
        kResultOk
    }
}

impl IAudioProcessorTrait for Sound {
    unsafe fn setBusArrangements(
        &self,
        ins: *mut SpeakerArrangement,
        many_in: i32,
        outs: *mut SpeakerArrangement,
        many_out: i32,
    ) -> tresult {
        self.seen.note("arrange");
        assert!(!self.on.get(), "only while it is off");
        let has = i32::from(self.seen.takes.load(Relaxed) != NOTHING);
        let more = self.seen.more.lock().unwrap();
        let outputs = 1 + more.len() as i32;
        assert_eq!((many_in, many_out), (has, outputs), "as many as it said");
        for (k, (name, many)) in more.iter().enumerate() {
            let asked = unsafe { *outs.add(k + 1) }.count_ones();
            assert_eq!(asked as i32, *many, "{name}: as it has it");
        }
        let is_stereo = |at: *mut SpeakerArrangement| unsafe { *at } == SpeakerArr::kStereo;
        let stereo = (has == 0 || is_stereo(ins)) && is_stereo(outs);
        match stereo && !self.seen.is_mono.load(Relaxed) {
            true => kResultTrue,
            false => kResultFalse,
        }
    }

    unsafe fn getBusArrangement(
        &self,
        _way: BusDirection,
        index: i32,
        is: *mut SpeakerArrangement,
    ) -> tresult {
        let more = self.seen.more.lock().unwrap();
        let Some((_, many)) = more.get((index as usize).wrapping_sub(1)) else {
            return kResultFalse;
        };
        unsafe {
            *is = match many {
                1 => SpeakerArr::kMono,
                _ => SpeakerArr::kStereo,
            }
        };
        kResultOk
    }

    unsafe fn canProcessSampleSize(&self, size: i32) -> tresult {
        match size == SymbolicSampleSizes_::kSample32 as i32 {
            true => kResultTrue,
            false => kResultFalse,
        }
    }

    unsafe fn getLatencySamples(&self) -> u32 {
        self.seen.late.load(Relaxed)
    }

    unsafe fn setupProcessing(&self, setup: *mut ProcessSetup) -> tresult {
        self.seen.note("setup");
        assert!(!self.on.get(), "only while it is off");
        let setup = unsafe { &*setup };
        *self.seen.setup.lock().unwrap() = (
            setup.processMode,
            setup.maxSamplesPerBlock,
            setup.sampleRate,
        );
        kResultOk
    }

    unsafe fn setProcessing(&self, on: TBool) -> tresult {
        self.seen.note(if on != 0 { "goes" } else { "stops" });
        assert!(self.on.get(), "only while it is on");
        self.going.set(on != 0);
        kNotImplemented
    }

    // Says nothing of its output, which the host must then have
    // cleared.
    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        assert!(self.on.get() && self.going.get());
        let data = unsafe { &*data };
        let has = i32::from(self.seen.takes.load(Relaxed) != NOTHING);
        let on_outs = self.seen.on_outs.lock().unwrap();
        let outputs = 1 + self.seen.more.lock().unwrap().len();
        assert_eq!((data.numInputs, data.numOutputs), (has, outputs as i32));
        if self.seen.late.load(Relaxed) > 0 {
            let out = unsafe { &*data.outputs };
            for ch in 0..out.numChannels as usize {
                let at = unsafe { *out.__field0.channelBuffers32.add(ch) };
                unsafe { std::slice::from_raw_parts_mut(at, data.numSamples as usize) }.fill(0.25);
            }
        }
        for k in (1..outputs).filter(|k| on_outs.contains(&(*k as i32))) {
            let out = unsafe { &*data.outputs.add(k) };
            for ch in 0..out.numChannels as usize {
                let at = unsafe { *out.__field0.channelBuffers32.add(ch) };
                let sound = unsafe { std::slice::from_raw_parts_mut(at, data.numSamples as usize) };
                sound.fill(k as f32);
            }
        }
        assert_eq!(data.inputs.is_null(), has == 0);
        self.seen.blocks.fetch_add(1, Relaxed);
        self.seen.hears(data);
        if let Some((_, points)) = self
            .seen
            .points
            .lock()
            .unwrap()
            .iter()
            .find(|(id, _)| *id == LEVEL)
        {
            self.level.set(points.last().unwrap().1);
        }
        let said = unsafe { ComRef::from_raw(data.outputParameterChanges) }.unwrap();
        for (id, value) in self.seen.says.lock().unwrap().drain(..) {
            let mut at = 0;
            unsafe {
                let queue = said.addParameterData(&id, &mut at);
                let queue = ComRef::from_raw(queue).expect("room");
                assert_eq!(queue.addPoint(0, value, &mut at), kResultOk);
            }
        }
        if self.seen.fails.load(Relaxed) {
            unsafe { **(*data.outputs).__field0.channelBuffers32 = 1.0 };
            return kResultFalse;
        }
        kResultOk
    }

    unsafe fn getTailSamples(&self) -> u32 {
        self.seen.tail.load(Relaxed)
    }
}

impl Seen {
    // Room is made by the first block, so that none after it allocates.
    fn hears(&self, data: &ProcessData) {
        let told = unsafe { ComRef::from_raw(data.inputParameterChanges) }.unwrap();
        let mut points = self.points.lock().unwrap();
        points.clear();
        for k in 0..unsafe { told.getParameterCount() } {
            let queue = unsafe { ComRef::from_raw(told.getParameterData(k)) }.unwrap();
            let point = |k| {
                let (mut at, mut value) = (0, 0.0);
                assert_eq!(unsafe { queue.getPoint(k, &mut at, &mut value) }, kResultOk);
                assert!(at < data.numSamples, "past the end");
                (at, value)
            };
            let all = (0..unsafe { queue.getPointCount() }).map(point).collect();
            points.push((unsafe { queue.getParameterId() }, all));
        }
        let events = unsafe { ComRef::from_raw(data.inputEvents) }.unwrap();
        let mut notes = self.notes.lock().unwrap();
        notes.clear();
        for k in 0..unsafe { events.getEventCount() } {
            let mut ev: Event = unsafe { std::mem::zeroed() };
            assert_eq!(unsafe { events.getEvent(k, &mut ev) }, kResultOk);
            // All three begin alike, and the last two are as hard at
            // the same place.
            let (on, off) = unsafe { (ev.__field0.noteOn, ev.__field0.noteOff) };
            let hard = if ev.r#type == 0 {
                on.velocity
            } else {
                off.velocity
            };
            notes.push((ev.r#type, on.pitch, hard, ev.sampleOffset));
        }
        *self.context.lock().unwrap() = unsafe { data.processContext.as_ref() }.copied();
    }
}

impl IConnectionPointTrait for Sound {
    // Speaks to the other half as soon as it can, in a message it has
    // the host make.
    unsafe fn connect(&self, other: *mut IConnectionPoint) -> tresult {
        self.seen.note("sound.connect");
        let other = unsafe { ComRef::from_raw(other) }.unwrap().to_com_ptr();
        let host = self.host.borrow().clone().unwrap();
        let (mut cid, mut iid) = (
            IMessage::IID.map(|b| b as i8),
            IMessage::IID.map(|b| b as i8),
        );
        let mut made = std::ptr::null_mut();
        unsafe {
            assert_eq!(
                host.createInstance(&mut cid, &mut iid, &mut made),
                kResultOk
            );
            let message = ComPtr::from_raw(made as *mut IMessage).unwrap();
            message.setMessageID(c"hello".as_ptr());
            let list = ComRef::from_raw(message.getAttributes()).unwrap();
            let words: Vec<TChar> = "there".encode_utf16().chain([0]).collect();
            list.setString(c"words".as_ptr(), words.as_ptr());
            list.setBinary(c"bytes".as_ptr(), [1u8, 2, 3].as_ptr().cast(), 3);
            list.setFloat(c"half".as_ptr(), 0.5);
            other.notify(message.as_ptr());
        }
        *self.other.borrow_mut() = Some(other);
        kResultOk
    }

    unsafe fn disconnect(&self, _other: *mut IConnectionPoint) -> tresult {
        self.seen.note("sound.disconnect");
        *self.other.borrow_mut() = None;
        kResultOk
    }

    unsafe fn notify(&self, _message: *mut IMessage) -> tresult {
        kResultFalse
    }
}

struct Words {
    seen: Arc<Seen>,
    values: RefCell<Vec<(u32, f64)>>,
    connected: Cell<bool>,
}

impl Words {
    fn new(seen: Arc<Seen>) -> Self {
        Self {
            seen,
            values: RefCell::new(vec![(LEVEL, 0.5), (SHAPE, 0.0), (METER, 0.0), (WHEEL, 0.0)]),
            connected: Cell::new(false),
        }
    }
}

impl Drop for Words {
    fn drop(&mut self) {
        self.seen.gone.fetch_add(1, Relaxed);
    }
}

impl Class for Words {
    type Interfaces = (
        IEditController,
        IConnectionPoint,
        IUnitInfo,
        IMidiMapping,
        ChannelContext::IInfoListener,
    );
}

impl IPluginBaseTrait for Words {
    unsafe fn initialize(&self, context: *mut FUnknown) -> tresult {
        self.seen.note("words.initialize");
        assert!(!context.is_null());
        match self.seen.refuses.load(Relaxed) == 2 {
            true => kResultFalse,
            false => kResultOk,
        }
    }

    unsafe fn terminate(&self) -> tresult {
        self.seen.note("words.terminate");
        assert!(!self.connected.get(), "it is still connected");
        assert!(
            self.seen.handler.lock().unwrap().is_none(),
            "it still has a host"
        );
        kResultOk
    }
}

const BENT: f64 = 2.0;

impl IEditControllerTrait for Words {
    unsafe fn setComponentState(&self, from: *mut IBStream) -> tresult {
        let from = unsafe { ComRef::from_raw(from) }.unwrap();
        let (mut kept, mut read) = ([0u8; 8], 0);
        unsafe { from.read(kept.as_mut_ptr().cast(), 8, &mut read) };
        assert_eq!(read, 8);
        unsafe { self.setParamNormalized(LEVEL, f64::from_le_bytes(kept)) }
    }

    // It keeps which of its pages was open.
    unsafe fn setState(&self, from: *mut IBStream) -> tresult {
        self.seen.note("words.setState");
        let from = unsafe { ComRef::from_raw(from) }.unwrap();
        let (mut kept, mut read) = ([0u8; 4], 0);
        unsafe { from.read(kept.as_mut_ptr().cast(), 4, &mut read) };
        assert_eq!(&kept, b"page");
        kResultOk
    }

    unsafe fn getState(&self, to: *mut IBStream) -> tresult {
        let to = unsafe { ComRef::from_raw(to) }.unwrap();
        // One that is not asked how much was written.
        unsafe { to.write(b"page".as_ptr().cast_mut().cast(), 4, std::ptr::null_mut()) }
    }

    unsafe fn getParameterCount(&self) -> i32 {
        4
    }

    unsafe fn getParameterInfo(&self, index: i32, info: *mut ParameterInfo) -> tresult {
        let info = unsafe { &mut *info };
        let all = [
            (LEVEL, "Level", "dB", 0, 2, Flag::kCanAutomate as i32),
            (SHAPE, "Shape", "", 4, 0, Flag::kCanAutomate as i32),
            (METER, "Heard", "", 0, 0, Flag::kIsReadOnly as i32),
            (WHEEL, "Wheel", "", 0, 0, Flag::kIsHidden as i32),
        ];
        let (id, title, units, steps, unit, flags) = all[index as usize];
        (info.id, info.stepCount, info.unitId, info.flags) = (id, steps, unit, flags);
        info.defaultNormalizedValue = if id == LEVEL { 0.5 } else { 0.0 };
        wide(title, &mut info.title);
        wide(units, &mut info.units);
        kResultOk
    }

    unsafe fn getParamStringByValue(&self, id: u32, at: f64, into: *mut String128) -> tresult {
        let plain = unsafe { self.normalizedParamToPlain(id, at) };
        wide(&format!("{plain:.1}"), unsafe { &mut *into });
        kResultOk
    }

    unsafe fn getParamValueByString(&self, id: u32, from: *mut TChar, at: *mut f64) -> tresult {
        let long = (0..).take_while(|k| unsafe { *from.add(*k) } != 0).count();
        let text = String::from_utf16(unsafe { std::slice::from_raw_parts(from, long) }).unwrap();
        // Strict: a number alone.
        let Ok(plain) = text.parse() else {
            return kResultFalse;
        };
        unsafe { *at = self.plainParamToNormalized(id, plain) };
        kResultOk
    }

    unsafe fn normalizedParamToPlain(&self, id: u32, at: f64) -> f64 {
        match id {
            LEVEL => at.powf(BENT) * 48.0 - 24.0,
            _ => at,
        }
    }

    unsafe fn plainParamToNormalized(&self, id: u32, plain: f64) -> f64 {
        match id {
            LEVEL => ((plain + 24.0) / 48.0).max(0.0).powf(1.0 / BENT),
            _ => plain,
        }
    }

    unsafe fn getParamNormalized(&self, id: u32) -> f64 {
        let values = self.values.borrow();
        values
            .iter()
            .find(|(has, _)| *has == id)
            .map_or(0.0, |v| v.1)
    }

    unsafe fn setParamNormalized(&self, id: u32, to: f64) -> tresult {
        let mut values = self.values.borrow_mut();
        match values.iter_mut().find(|(has, _)| *has == id) {
            Some(value) => {
                value.1 = to;
                kResultOk
            }
            None => kInvalidArgument,
        }
    }

    unsafe fn setComponentHandler(&self, handler: *mut IComponentHandler) -> tresult {
        let handler = unsafe { ComRef::from_raw(handler) };
        *self.seen.handler.lock().unwrap() = handler.map(|h| Handler(h.to_com_ptr()));
        kResultOk
    }

    unsafe fn createView(&self, name: FIDString) -> *mut IPlugView {
        assert_eq!(unsafe { CStr::from_ptr(name) }, c"editor");
        self.seen.note("view.create");
        if self.seen.has_no_editor.load(Relaxed) {
            return std::ptr::null_mut();
        }
        *self.seen.size.lock().unwrap() = (600, 400);
        let view = ComWrapper::new(View(self.seen.clone(), Cell::new(false)));
        view.to_com_ptr::<IPlugView>().unwrap().into_raw()
    }
}

impl IConnectionPointTrait for Words {
    unsafe fn connect(&self, _other: *mut IConnectionPoint) -> tresult {
        self.seen.note("words.connect");
        self.connected.set(true);
        kResultOk
    }

    unsafe fn disconnect(&self, _other: *mut IConnectionPoint) -> tresult {
        self.seen.note("words.disconnect");
        self.connected.set(false);
        kResultOk
    }

    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        let message = unsafe { ComRef::from_raw(message) }.unwrap();
        assert_eq!(unsafe { CStr::from_ptr(message.getMessageID()) }, c"hello");
        let list = unsafe { ComRef::from_raw(message.getAttributes()) }.unwrap();
        let (mut words, mut half) = ([7 as TChar; 4], 0.0);
        let (mut bytes, mut long) = (std::ptr::null(), 0);
        unsafe {
            list.getString(c"words".as_ptr(), words.as_mut_ptr(), 8);
            list.getFloat(c"half".as_ptr(), &mut half);
            list.getBinary(c"bytes".as_ptr(), &mut bytes, &mut long);
            let bytes = std::slice::from_raw_parts(bytes as *const u8, long as usize);
            assert_eq!(
                (read_wide(&words).as_str(), half, bytes),
                ("the", 0.5, &[1, 2, 3][..])
            );
        }
        self.seen.spoke.store(true, Relaxed);
        kResultOk
    }
}

impl IUnitInfoTrait for Words {
    unsafe fn getUnitCount(&self) -> i32 {
        3
    }

    unsafe fn getUnitInfo(&self, index: i32, info: *mut UnitInfo) -> tresult {
        let info = unsafe { &mut *info };
        let all = [
            (0, kNoParentUnitId, "Root"),
            (1, 0, "Band 1"),
            (2, 1, "Output"),
        ];
        let (id, parent, name) = all[index as usize];
        (info.id, info.parentUnitId) = (id, parent);
        wide(name, &mut info.name);
        kResultOk
    }

    unsafe fn getProgramListCount(&self) -> i32 {
        0
    }

    unsafe fn getProgramListInfo(&self, _: i32, _: *mut ProgramListInfo) -> tresult {
        kResultFalse
    }

    unsafe fn getProgramName(&self, _: i32, _: i32, _: *mut String128) -> tresult {
        kResultFalse
    }

    unsafe fn getProgramInfo(
        &self,
        _: i32,
        _: i32,
        _: vst3::Steinberg::Vst::CString,
        _: *mut String128,
    ) -> tresult {
        kResultFalse
    }

    unsafe fn hasProgramPitchNames(&self, _: i32, _: i32) -> tresult {
        kResultFalse
    }

    unsafe fn getProgramPitchName(&self, _: i32, _: i32, _: i16, _: *mut String128) -> tresult {
        kResultFalse
    }

    unsafe fn getSelectedUnit(&self) -> i32 {
        0
    }

    unsafe fn selectUnit(&self, _: i32) -> tresult {
        kResultFalse
    }

    unsafe fn getUnitByBus(
        &self,
        _: MediaType,
        _: BusDirection,
        _: i32,
        _: i32,
        _: *mut i32,
    ) -> tresult {
        kResultFalse
    }

    unsafe fn setUnitProgramData(&self, _: i32, _: i32, _: *mut IBStream) -> tresult {
        kResultFalse
    }
}

impl IMidiMappingTrait for Words {
    // The modulation wheel of the third channel, and nothing else.
    unsafe fn getMidiControllerAssignment(
        &self,
        bus: i32,
        channel: i16,
        kind: CtrlNumber,
        id: *mut ParamID,
    ) -> tresult {
        if (bus, channel, kind) != (0, 2, 1) {
            return kResultFalse;
        }
        unsafe { *id = WHEEL };
        kResultTrue
    }
}

impl ChannelContext::IInfoListenerTrait for Words {
    unsafe fn setChannelContextInfos(&self, list: *mut IAttributeList) -> tresult {
        let list = unsafe { ComRef::from_raw(list) }.unwrap();
        let (mut name, mut long): (String128, i64) = ([7; 128], 0);
        unsafe {
            let bytes = size_of::<String128>() as u32;
            list.getString(ChannelContext::kChannelNameKey, name.as_mut_ptr(), bytes);
            list.getInt(ChannelContext::kChannelNameLengthKey, &mut long);
        }
        *self.seen.track.lock().unwrap() = (read_wide(&name), long);
        kResultOk
    }
}

// Its editor, and whether it is in a window.
struct View(Arc<Seen>, Cell<bool>);

impl Drop for View {
    fn drop(&mut self) {
        self.0.note("view.gone");
    }
}

impl Class for View {
    type Interfaces = (IPlugView, IPlugViewContentScaleSupport);
}

impl IPlugViewTrait for View {
    unsafe fn isPlatformTypeSupported(&self, kind: FIDString) -> tresult {
        match unsafe { CStr::from_ptr(kind) == CStr::from_ptr(kPlatformTypeHWND) } {
            true => kResultTrue,
            false => kResultFalse,
        }
    }

    unsafe fn attached(&self, parent: *mut c_void, _kind: FIDString) -> tresult {
        self.0.note("view.attached");
        self.1.set(true);
        self.0.window.lock().unwrap().0 = parent as usize;
        kResultOk
    }

    unsafe fn removed(&self) -> tresult {
        self.0.note("view.removed");
        assert!(self.1.replace(false), "it was in a window");
        kResultOk
    }

    unsafe fn onWheel(&self, _: f32) -> tresult {
        kResultFalse
    }

    unsafe fn onKeyDown(&self, _: char16, _: i16, _: i16) -> tresult {
        kResultFalse
    }

    unsafe fn onKeyUp(&self, _: char16, _: i16, _: i16) -> tresult {
        kResultFalse
    }

    unsafe fn getSize(&self, size: *mut ViewRect) -> tresult {
        let (w, h) = *self.0.size.lock().unwrap();
        // Not from nought, which is allowed.
        unsafe {
            *size = ViewRect {
                left: 10,
                top: 20,
                right: 10 + w,
                bottom: 20 + h,
            }
        };
        kResultOk
    }

    unsafe fn onSize(&self, size: *mut ViewRect) -> tresult {
        self.0.note("view.onSize");
        let size = unsafe { &*size };
        *self.0.size.lock().unwrap() = (size.right - size.left, size.bottom - size.top);
        kResultOk
    }

    unsafe fn onFocus(&self, _: TBool) -> tresult {
        kResultOk
    }

    unsafe fn setFrame(&self, frame: *mut IPlugFrame) -> tresult {
        let frame = unsafe { ComRef::from_raw(frame) };
        *self.0.frame.lock().unwrap() = frame.map(|frame| frame.to_com_ptr());
        kResultOk
    }

    unsafe fn canResize(&self) -> tresult {
        kResultTrue
    }

    unsafe fn checkSizeConstraint(&self, size: *mut ViewRect) -> tresult {
        let size = unsafe { &mut *size };
        size.right = size.right.max(size.left + 300);
        size.bottom = size.bottom.max(size.top + 200);
        kResultTrue
    }
}

impl IPlugViewContentScaleSupportTrait for View {
    unsafe fn setContentScaleFactor(&self, scale: f32) -> tresult {
        self.0.window.lock().unwrap().1 = scale;
        kResultOk
    }
}

impl Seen {
    /// Has its editor ask to be another size. Only the editor's test,
    /// which runs where there are windows, asks.
    #[cfg(windows)]
    pub fn asks_for_size(&self, w: i32, h: i32) {
        let frame = self.frame.lock().unwrap();
        let frame = frame.as_ref().expect("it has a frame");
        let mut size = ViewRect {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        assert_eq!(
            unsafe { frame.resizeView(std::ptr::null_mut(), &mut size) },
            kResultTrue
        );
    }
}
