//! A held VST3, as the thread that made it has it.
//!
//! The format makes a plugin of two halves, one that sounds and one
//! that has the words and the editor. They may be one object or two,
//! and are never to be taken for the same: what one is told the other
//! hears only from here.

use super::context::{self, Context, UID, WHO};
use super::notes::{Attributes, Message, One};
use super::runs::{self, Runs};
use super::state::{self, COMPONENT, CONTROLLER, PENDING, Stream};
use super::units::{Unit, Units};
use super::values::Values;
use super::{editor, wide};
use crate::held::{Asked, Holds, Owned, Setting};
use crate::runs::{Moved, Plays, Shape, What};
use crate::{Refused, marks};
use ::vst3::Steinberg::Vst::ChannelContext::{
    IInfoListener, IInfoListenerTrait, kChannelNameKey, kChannelNameLengthKey,
};
use ::vst3::Steinberg::Vst::ParameterInfo_::ParameterFlags_ as Flag;
use ::vst3::Steinberg::Vst::*;
use ::vst3::Steinberg::*;
use ::vst3::{ComPtr, ComRef, ComWrapper, Interface};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// The plugin and its host, which both halves have.
pub struct Made {
    component: ComPtr<IComponent>,
    pub sound: ComPtr<IAudioProcessor>,
    pub controller: Option<ComPtr<IEditController>>,
    // Whether the controller is the component by another name.
    is_one: bool,
    pub context: ComWrapper<Context>,
    /// Whether it is rendered to a file.
    pub offline: AtomicBool,
    // Whether all its outputs are to be on, and whether they last were.
    every: AtomicBool,
    were: AtomicBool,
}

// What each thread may ask of it is kept to by the two halves.
unsafe impl Send for Made {}
unsafe impl Sync for Made {}

// Whether it did as it was asked, or has nothing to do for it.
fn went(answer: tresult) -> bool {
    answer == kResultOk || answer == kNotImplemented
}

const AUDIO: MediaType = MediaTypes_::kAudio as MediaType;
const NOTES: MediaType = MediaTypes_::kEvent as MediaType;
const IN: BusDirection = BusDirections_::kInput as BusDirection;
const OUT: BusDirection = BusDirections_::kOutput as BusDirection;

impl Made {
    fn buses(&self, media: MediaType, way: BusDirection) -> i32 {
        unsafe { self.component.getBusCount(media, way) }.max(0)
    }

    fn bus(&self, way: BusDirection, k: i32) -> Option<BusInfo> {
        let mut info: BusInfo = unsafe { std::mem::zeroed() };
        let has = unsafe { self.component.getBusInfo(AUDIO, way, k, &mut info) } == kResultOk;
        has.then_some(info)
    }

    fn channels(&self, way: BusDirection) -> Vec<usize> {
        let many = |k| {
            let many = self.bus(way, k).map(|info| info.channelCount);
            many.and_then(|many| usize::try_from(many).ok())
                .unwrap_or(0)
        };
        (0..self.buses(AUDIO, way)).map(many).collect()
    }

    // Whether all it takes in are sidechains: the main one, if there is
    // one, is the first.
    fn has_no_main(&self) -> bool {
        let first = self.bus(IN, 0).map(|info| info.busType as BusTypes);
        self.buses(AUDIO, IN) > 0 && first == Some(BusTypes_::kAux)
    }

    fn shape(&self) -> Shape {
        Shape {
            ins: self.channels(IN),
            outs: self.channels(OUT),
            midi: self.buses(NOTES, IN) > 0,
            notes: self.buses(NOTES, OUT) > 0,
            no_main: self.has_no_main(),
        }
    }

    // Asks for two channels in and two out, and the rest as it has
    // them. One that would have it otherwise is asked what it has.
    fn arrange(&self) {
        let side = |way| -> Vec<SpeakerArrangement> {
            let bus = |k| {
                let mut has = SpeakerArr::kStereo;
                if k > 0 || way == IN && self.has_no_main() {
                    unsafe { self.sound.getBusArrangement(way, k, &mut has) };
                }
                has
            };
            (0..self.buses(AUDIO, way)).map(bus).collect()
        };
        let (mut ins, mut outs) = (side(IN), side(OUT));
        unsafe {
            self.sound.setBusArrangements(
                ins.as_mut_ptr(),
                ins.len() as i32,
                outs.as_mut_ptr(),
                outs.len() as i32,
            )
        };
    }

    // The ends the two halves speak over, if they are two and speak.
    fn ends(&self) -> Option<(ComPtr<IConnectionPoint>, ComPtr<IConnectionPoint>)> {
        let controller = self.controller.as_ref().filter(|_| !self.is_one)?;
        self.component.cast().zip(controller.cast())
    }
}

impl crate::held::Made for Made {
    fn ready(&self, rate: f64, block: usize) -> bool {
        let mode = match self.offline.load(Ordering::Relaxed) {
            true => ProcessModes_::kOffline,
            false => ProcessModes_::kRealtime,
        };
        let singles = SymbolicSampleSizes_::kSample32 as i32;
        let mut setup = ProcessSetup {
            processMode: mode as i32,
            symbolicSampleSize: singles,
            maxSamplesPerBlock: i32::try_from(block).unwrap_or(i32::MAX),
            sampleRate: rate,
        };
        unsafe {
            if self.sound.canProcessSampleSize(singles) != kResultTrue {
                return false;
            }
            self.arrange();
            if !went(self.sound.setupProcessing(&mut setup)) {
                return false;
            }
            for k in 0..self.buses(AUDIO, IN) {
                self.component.activateBus(AUDIO, IN, k, 1);
            }
            self.component.activateBus(AUDIO, OUT, 0, 1);
            // Said only where it is not as it is made, which is off.
            let every = self.every.load(Ordering::Relaxed);
            if self.were.swap(every, Ordering::Relaxed) || every {
                for k in 1..self.buses(AUDIO, OUT) {
                    self.component.activateBus(AUDIO, OUT, k, every.into());
                }
            }
            if self.buses(NOTES, IN) > 0 {
                self.component.activateBus(NOTES, IN, 0, 1);
            }
            if self.buses(NOTES, OUT) > 0 {
                self.component.activateBus(NOTES, OUT, 0, 1);
            }
            went(self.component.setActive(1))
        }
    }

    fn rest(&self) {
        unsafe { self.component.setActive(0) };
    }

    fn end(&self) {
        unsafe {
            if let Some((component, controller)) = self.ends() {
                component.disconnect(controller.as_ptr());
                controller.disconnect(component.as_ptr());
            }
            if let Some(controller) = &self.controller {
                controller.setComponentHandler(std::ptr::null_mut());
                if !self.is_one {
                    controller.terminate();
                }
            }
            self.component.terminate();
        }
    }
}

// What is known of each setting, and in which order.
struct Row {
    info: ParameterInfo,
    unit: Unit,
    // Whether it is whole numbers and no others.
    whole: bool,
}

pub struct Held {
    owned: Owned<Made>,
    // What it goes by, as a project has it.
    class: String,
    shape: Shape,
    values: RefCell<Arc<Values>>,
    // Asked for once, and again when it says they are others.
    rows: RefCell<Option<Rc<Vec<Row>>>>,
    units: RefCell<Rc<Units>>,
    // Whether it is one of ours, that can say which it is, and which.
    ours: bool,
    uid: Cell<Option<u64>>,
    // Whether it has said it has no editor. It cannot be asked without
    // making one.
    no_editor: Cell<bool>,
}

fn create<I: Interface>(factory: &ComRef<IPluginFactory>, class: &TUID) -> Option<ComPtr<I>> {
    let mut made: *mut c_void = std::ptr::null_mut();
    let iid = I::IID.as_ptr().cast();
    let answer = unsafe { factory.createInstance(class.as_ptr(), iid, &mut made) };
    let made = unsafe { ComPtr::from_raw(made.cast::<I>()) };
    made.filter(|_| answer == kResultOk)
}

impl Held {
    /// The one `factory` makes of `class`, which goes by `name`. As a
    /// `copy` of another, one of ours is told that it is.
    pub fn new(
        factory: ComRef<IPluginFactory>,
        class: &TUID,
        name: &str,
        copy: bool,
        ours: bool,
    ) -> Result<Self, Refused> {
        let context = Context::new(copy);
        let host = context::at::<FUnknown>(&context);
        let component: ComPtr<IComponent> =
            create(&factory, class).ok_or(Refused::WouldNotStart)?;
        if unsafe { component.initialize(host) } != kResultOk {
            return Err(Refused::WouldNotStart);
        }
        let refuse = || {
            unsafe { component.terminate() };
            Refused::WouldNotStart
        };
        let sound = component.cast::<IAudioProcessor>().ok_or_else(refuse)?;
        let same = component.cast::<IEditController>();
        let is_one = same.is_some();
        let other = || {
            let mut class: TUID = [0; 16];
            let told = unsafe { component.getControllerClassId(&mut class) };
            create::<IEditController>(&factory, &class).filter(|_| told == kResultOk)
        };
        let controller = same.or_else(other);
        if let Some(controller) = controller.as_ref().filter(|_| !is_one)
            && unsafe { controller.initialize(host) } != kResultOk
        {
            return Err(refuse());
        }

        let made = Made {
            component,
            sound,
            controller,
            is_one,
            context,
            offline: AtomicBool::new(false),
            every: AtomicBool::new(false),
            were: AtomicBool::new(false),
        };
        if let Some(controller) = &made.controller {
            unsafe { controller.setComponentHandler(context::at(&made.context)) };
        }
        if let Some((component, controller)) = made.ends() {
            unsafe {
                component.connect(controller.as_ptr());
                controller.connect(component.as_ptr());
            }
        }
        made.arrange();
        let held = Self {
            shape: made.shape(),
            owned: Owned::new(made),
            class: name.to_string(),
            values: RefCell::default(),
            rows: RefCell::default(),
            units: RefCell::default(),
            ours,
            uid: Cell::new(None),
            no_editor: Cell::new(false),
        };
        // One half may begin otherwise than as the other says it does.
        if let Some(begins) = held.component_state() {
            held.mirror(&begins);
        }
        held.keep_values();
        Ok(held)
    }

    fn made(&self) -> &Made {
        self.owned.made()
    }

    fn controller(&self) -> Option<&ComPtr<IEditController>> {
        self.made().controller.as_ref()
    }

    // Somewhere to keep where its settings are, for as many as it now
    // has.
    fn keep_values(&self) {
        let Some(controller) = self.controller() else {
            return;
        };
        let rows = self.rows();
        let one = |row: &Row| {
            let id = row.info.id;
            let movable = has(&row.info, Flag::kCanAutomate as i32)
                && !has(&row.info, Flag::kIsReadOnly as i32);
            (id, movable, unsafe { controller.getParamNormalized(id) })
        };
        let values = Arc::new(Values::new(rows.iter().map(one)));
        self.made().context.keep_in(values.clone());
        *self.values.borrow_mut() = values;
    }

    // Tells the half with the words of what the other has heard.
    fn catch_up(&self) {
        if let Some(controller) = self.controller() {
            self.values.borrow().news(|id, value| {
                unsafe { controller.setParamNormalized(id, value) };
            });
        }
    }

    fn rows(&self) -> Rc<Vec<Row>> {
        if let Some(rows) = &*self.rows.borrow() {
            return rows.clone();
        }
        let rows = Rc::new(self.asked_rows());
        let units = rows.iter().map(|row| (row.info.id, row.unit)).collect();
        *self.units.borrow_mut() = Rc::new(units);
        *self.rows.borrow_mut() = Some(rows.clone());
        rows
    }

    fn asked_rows(&self) -> Vec<Row> {
        let Some(controller) = self.controller() else {
            return Vec::new();
        };
        (0..unsafe { controller.getParameterCount() })
            .filter_map(|k| {
                let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
                (unsafe { controller.getParameterInfo(k, &mut info) } == kResultOk).then_some(info)
            })
            .map(|info| {
                let plain = |x| unsafe { controller.normalizedParamToPlain(info.id, x) };
                let told = |x| unsafe { controller.plainParamToNormalized(info.id, x) };
                let unit = Unit::of(info.stepCount, plain, told);
                let whole = unit.is_whole(info.stepCount, plain);
                Row { info, unit, whole }
            })
            .collect()
    }

    fn unit(&self, id: u32) -> Option<Unit> {
        self.rows();
        self.units.borrow().get(&id).copied()
    }

    // The names of the groups its settings are in, each with those it
    // is in itself.
    fn groups(&self) -> BTreeMap<i32, String> {
        let mut all: BTreeMap<i32, (i32, String)> = BTreeMap::new();
        let controller = self.controller();
        if let Some(units) = controller.and_then(|c| c.cast::<IUnitInfo>()) {
            for k in 0..unsafe { units.getUnitCount() } {
                let mut info: UnitInfo = unsafe { std::mem::zeroed() };
                if unsafe { units.getUnitInfo(k, &mut info) } == kResultOk {
                    all.insert(info.id, (info.parentUnitId, wide(&info.name)));
                }
            }
        }
        // The one that all are in is the plugin, and says nothing.
        let path = |id: i32| {
            let mut names = Vec::new();
            let mut at = id;
            while at != kRootUnitId
                && let Some((parent, name)) = all.get(&at)
                && names.len() < 8
            {
                names.push(name.as_str());
                at = *parent;
            }
            names.reverse();
            names.join("/")
        };
        all.keys().map(|id| (*id, path(*id))).collect()
    }

    fn component_state(&self) -> Option<Vec<u8>> {
        let stream = Stream::of(&[]);
        let to = stream.to_com_ptr::<IBStream>()?;
        let answer = unsafe { self.made().component.getState(to.as_ptr()) };
        // One with nothing to keep has nothing written.
        went(answer).then(|| stream.written())
    }

    fn controller_state(&self) -> Option<Vec<u8>> {
        let controller = self.controller().filter(|_| !self.made().is_one)?;
        let stream = Stream::of(&[]);
        let to = stream.to_com_ptr::<IBStream>()?;
        let kept = unsafe { controller.getState(to.as_ptr()) } == kResultOk;
        Some(stream.written()).filter(|state| kept && !state.is_empty())
    }

    // Shows the half with the words what the other was opened with.
    fn mirror(&self, state: &[u8]) {
        if let Some(controller) = self.controller().filter(|_| !state.is_empty())
            && let Some(from) = Stream::of(state).to_com_ptr::<IBStream>()
        {
            unsafe { controller.setComponentState(from.as_ptr()) };
        }
    }

    // Where each setting got to that the half that saves has not been
    // told of.
    fn pending(&self) -> Vec<u8> {
        let edits = self.made().context.edits.lock();
        let edits = edits.unwrap_or_else(|e| e.into_inner());
        let to = edits.iter().filter_map(|edit| match edit.moved.what {
            What::To(value) => Some((edit.moved.id, value)),
            _ => None,
        });
        to.flat_map(|(id, value)| {
            let (id, value) = (id.to_le_bytes(), value.to_le_bytes());
            id.into_iter().chain(value)
        })
        .collect()
    }

    // Takes those a state came with as if they had just been moved,
    // and forgets any from before it.
    fn take_pending(&self, kept: &[u8]) {
        let context = &self.made().context;
        let lock = || context.edits.lock().unwrap_or_else(|e| e.into_inner());
        lock().clear();
        for [a, b, c, d, value @ ..] in kept.as_chunks::<12>().0 {
            let id = u32::from_le_bytes([*a, *b, *c, *d]);
            let value = f64::from_le_bytes(*value);
            if let Some(controller) = self.controller()
                && value.is_finite()
            {
                unsafe {
                    controller.setParamNormalized(id, value.clamp(0.0, 1.0));
                    context.performEdit(id, value);
                }
            }
        }
        lock().iter_mut().for_each(|edit| edit.told = true);
    }
}

fn has(info: &ParameterInfo, flag: i32) -> bool {
    info.flags & flag != 0
}

impl Holds for Held {
    fn of_library(&mut self, lives: Arc<()>) {
        self.owned.of_library(lives);
    }

    fn shape(&self) -> Shape {
        self.shape.clone()
    }

    fn out_names(&self) -> Vec<String> {
        let made = self.made();
        let name = |k| {
            made.bus(OUT, k)
                .map_or(String::new(), |info| wide(&info.name))
        };
        (0..made.buses(AUDIO, OUT)).map(name).collect()
    }

    fn every_output(&self, on: bool) {
        self.made().every.store(on, Ordering::Relaxed);
    }

    fn start(&mut self, rate: f64, block: usize) -> Result<Box<dyn Plays>, Refused> {
        self.catch_up();
        self.owned.start(rate, block)?;
        // It says so while it is started, where it is later than it
        // was, in the words for asking to be started again. It has
        // been, and whoever did asks how late it is after.
        self.made()
            .context
            .marks
            .done(marks::RESTART | marks::LATENCY);
        // It may have said that these are others than they were.
        self.shape = self.made().shape();
        self.keep_values();
        let mapping = self
            .controller()
            .and_then(|controller| controller.cast::<IMidiMapping>());
        let stand_ins = runs::stand_ins(|channel, kind| {
            let (mapping, mut id) = (mapping.as_ref()?, 0);
            let has = unsafe { mapping.getMidiControllerAssignment(0, channel, kind, &mut id) };
            (has == kResultTrue).then_some(id)
        });
        let made = self.owned.made().clone();
        let values = self.values.borrow().clone();
        let runs = Runs::new(made, values, stand_ins, &self.shape, rate, self.ours);
        Ok(Box::new(runs))
    }

    fn tend(&self) -> Asked {
        self.catch_up();
        let context = &self.made().context;
        let marks = context.marks.take();
        let has = |mark: u32| marks & mark != 0;
        if has(marks::SETTINGS) {
            *self.rows.borrow_mut() = None;
        }
        // While it is ready to play each block tells of these. Kept,
        // since the half that plays has not heard them yet.
        let mut moved = Vec::new();
        if !self.owned.is_ready() {
            let mut edits = context.edits.lock().unwrap_or_else(|e| e.into_inner());
            let new = edits.iter_mut().filter(|edit| !edit.told);
            moved.extend(new.map(|edit| {
                edit.told = true;
                edit.moved
            }));
            edits.retain(|edit| matches!(edit.moved.what, What::To(_)));
        }
        let own = |one: Moved| match one.what {
            What::To(told) => Moved {
                what: What::To(self.own(one.id, told)),
                ..one
            },
            _ => one,
        };
        let moved = moved.into_iter().map(own).collect();
        Asked {
            restart: has(marks::RESTART),
            latency: has(marks::LATENCY),
            changed: has(marks::DIRTY),
            values: has(marks::VALUES),
            settings: has(marks::SETTINGS),
            moved,
        }
    }

    fn uid(&self) -> Option<u64> {
        if !self.ours || self.uid.get().is_some() {
            return self.uid.get();
        }
        let end = self.made().component.cast::<IConnectionPoint>()?;
        let asks = Message::of(WHO);
        let mut uid = 0;
        let answer = unsafe { end.notify(asks.as_ptr()) };
        let list = unsafe { ComRef::from_raw(asks.getAttributes()) }?;
        let said = unsafe { list.getInt(UID.as_ptr(), &mut uid) };
        self.uid
            .set((answer == kResultOk && said == kResultOk).then_some(uid as u64));
        self.uid.get()
    }

    fn latency(&self) -> u32 {
        unsafe { self.made().sound.getLatencySamples() }
    }

    fn tail(&self) -> Option<u32> {
        let tail = unsafe { self.made().sound.getTailSamples() };
        (tail < i32::MAX as u32).then_some(tail)
    }

    // The format says it only as a plugin is made ready.
    fn rendering(&self, on: bool) -> bool {
        let was = self.made().offline.swap(on, Ordering::Relaxed);
        if was != on && self.owned.is_ready() {
            self.made().context.marks.ask(marks::RESTART);
        }
        true
    }

    fn on_track(&self, name: &str) {
        let listener = self.controller().and_then(|c| c.cast::<IInfoListener>());
        let Some(listener) = listener else {
            return;
        };
        let name: Vec<TChar> = name.encode_utf16().collect();
        let list = Attributes::of([
            (kChannelNameLengthKey, One::Int(name.len() as i64)),
            (kChannelNameKey, One::Words(name)),
        ]);
        unsafe { listener.setChannelContextInfos(list.as_ptr()) };
    }

    fn settings(&self) -> Vec<Setting> {
        let groups = self.groups();
        let rows = self.rows();
        let setting = |row: &Row| {
            let info = &row.info;
            let (lo, hi) = row.unit.ends();
            let default = info.defaultNormalizedValue;
            Setting {
                id: info.id,
                title: wide(&info.title),
                group: groups.get(&info.unitId).cloned().unwrap_or_default(),
                lo,
                hi,
                default: self.own(info.id, default),
                stepped: row.whole,
                can_be_moved: has(info, Flag::kCanAutomate as i32)
                    && !has(info, Flag::kIsReadOnly as i32),
                shows: has(info, Flag::kIsReadOnly as i32),
                hidden: has(info, Flag::kIsHidden as i32),
                bypass: has(info, Flag::kIsBypass as i32),
            }
        };
        rows.iter().map(setting).collect()
    }

    fn value(&self, id: u32) -> Option<f64> {
        self.catch_up();
        self.unit(id)?;
        let told = unsafe { self.controller()?.getParamNormalized(id) };
        Some(self.own(id, told))
    }

    fn words(&self, id: u32, value: f64) -> Option<String> {
        let mut room: String128 = [0; 128];
        let told = self.to_play(id, value);
        let controller = self.controller()?;
        let said = unsafe { controller.getParamStringByValue(id, told, &mut room) };
        if said != kResultOk {
            return None;
        }
        // The format keeps the unit apart from the number, and not all
        // plugins do.
        let (said, units) = (wide(&room), self.units_of(id));
        Some(
            match units.is_empty() || said.trim_end().ends_with(&units) {
                true => said,
                false => format!("{said} {units}"),
            },
        )
    }

    fn read(&self, id: u32, written: &str) -> Option<f64> {
        let controller = self.controller()?;
        self.unit(id)?;
        let read = |written: &str| {
            let mut written: Vec<TChar> = written.encode_utf16().chain([0]).collect();
            let mut told = 0.0;
            let answer =
                unsafe { controller.getParamValueByString(id, written.as_mut_ptr(), &mut told) };
            (answer == kResultOk && told.is_finite()).then(|| self.own(id, told.clamp(0.0, 1.0)))
        };
        // As it was shown, and then without the unit that was added.
        let units = self.units_of(id);
        let bare = || written.trim_end().strip_suffix(&units).map(str::trim_end);
        read(written).or_else(|| read(bare().filter(|_| !units.is_empty())?))
    }

    fn to_play(&self, id: u32, value: f64) -> f64 {
        let told = match self.unit(id) {
            Some(Unit::Steps(count)) => value.round() / count,
            Some(Unit::Own(lo, hi)) => match self.controller() {
                Some(controller) => unsafe {
                    controller.plainParamToNormalized(id, value.clamp(lo, hi))
                },
                None => value,
            },
            _ => value,
        };
        told.clamp(0.0, 1.0)
    }

    fn own(&self, id: u32, told: f64) -> f64 {
        match self.unit(id) {
            Some(Unit::Steps(count)) => (told * count).round(),
            Some(Unit::Own(..)) => match self.controller() {
                Some(controller) => unsafe { controller.normalizedParamToPlain(id, told) },
                None => told,
            },
            _ => told,
        }
    }

    fn save(&self) -> Result<Vec<u8>, Refused> {
        self.catch_up();
        let component = self.component_state().ok_or(Refused::WouldNotSave)?;
        let mut parts = vec![(COMPONENT, component)];
        parts.extend(self.controller_state().map(|state| (CONTROLLER, state)));
        let pending = self.pending();
        parts.extend((!pending.is_empty()).then_some((PENDING, pending)));
        Ok(state::pack(&self.class, &parts))
    }

    fn open(&self, kept: &[u8]) -> Result<(), Refused> {
        let parts = state::unpack(&self.class, kept).ok_or(Refused::NotItsState)?;
        let part = |name: &state::Name| {
            let found = parts.iter().find(|(has, _)| has == name);
            found.map_or(&[][..], |(_, part)| *part)
        };
        // What it had moved by itself until now is not news any more.
        self.catch_up();
        let component = part(COMPONENT);
        if !component.is_empty() {
            let from = Stream::of(component).to_com_ptr::<IBStream>();
            let from = from.ok_or(Refused::NotItsState)?;
            if !went(unsafe { self.made().component.setState(from.as_ptr()) }) {
                return Err(Refused::NotItsState);
            }
            self.mirror(component);
        }
        let controller = part(CONTROLLER);
        if !controller.is_empty()
            && let Some(half) = self.controller().filter(|_| !self.made().is_one)
            && let Some(from) = Stream::of(controller).to_com_ptr::<IBStream>()
        {
            unsafe { half.setState(from.as_ptr()) };
        }
        self.take_pending(part(PENDING));
        self.see_values();
        Ok(())
    }

    fn has_editor(&self) -> bool {
        editor::KIND.is_some() && self.controller().is_some() && !self.no_editor.get()
    }

    fn editor(&self) -> Result<Rc<dyn crate::editor::Shows>, Refused> {
        let shown = editor::open(self.made());
        self.no_editor.set(matches!(shown, Err(Refused::NoEditor)));
        shown
    }
}

impl Held {
    fn units_of(&self, id: u32) -> String {
        let rows = self.rows();
        let row = rows.iter().find(|row| row.info.id == id);
        row.map_or(String::new(), |row| {
            wide(&row.info.units).trim().to_string()
        })
    }

    // Where its settings are once it has been opened: what the half
    // that plays then says of them is no move of anyone's.
    fn see_values(&self) {
        if let Some(controller) = self.controller() {
            let values = self.values.borrow();
            for row in self.rows().iter() {
                let id = row.info.id;
                values.heard(id, unsafe { controller.getParamNormalized(id) });
            }
        }
    }
}
