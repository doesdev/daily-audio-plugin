//! The audio side: buses from the spec, state by id, and a `Runner`
//! built off the audio thread that `process` only ever try-locks, so it
//! never waits. Meters go back to the host as read-only parameters.

use crate::context::{self, Saved};
use crate::events::{from_event, scale_of, to_event};
use crate::strings::copy_wstring;
use crate::{class_id, transport};
use kit::{Call, Desk, Keep, Plugin, Role, Runner, Sample, Scale, Shared, Sort, Spec, state};
use kit_webui::songs::Keeper;
use std::slice;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComRef};

// Smallest meter change worth reporting: a tenth of a dB or so.
const METER_STEP: f64 = 0.0005;

// The most sidechains a plugin may have: each has its arrangement
// kept.
const MOST_KEYS: usize = 4;

/// How often, at most, a meter is told to the host: an editor draws
/// no faster. Every one told is a parameter change the host must
/// queue on the audio thread and carry to another, so a meter that
/// moves all the time, told every block, is thousands a second at a
/// small buffer: enough to break up a session's audio, which it did.
pub const METERS_A_SECOND: f32 = 30.0;

pub struct Processor<P: Plugin> {
    spec: Spec,
    shared: Arc<Shared>,
    // Stopped, and waited for, when the processor goes.
    // Not begun until the host says whether this is a copy.
    linking: OnceLock<Option<kit::link::Running>>,
    // Made in setupProcessing; `process` try-locks it.
    runner: Mutex<Option<Runner<P>>>,
    // What the plugin keeps with a project beyond its settings.
    keep: Arc<Keep>,
    // Has it kept with what each song used, as its project is saved.
    songs: Keeper,
    // The plugin's own side off the audio thread, if it has one.
    desk: Option<Desk>,
    // How the desk reaches the host's own thread: VST3 has no way of
    // its own. Elsewhere it is reached when the host next calls.
    #[cfg(windows)]
    _knock: Option<kit_webui::Knock>,
    // Speaker arrangements in force, input then output.
    arrangement: [AtomicU64; 2],
    // And the sidechain's, for a plugin that has one.
    key: [AtomicU64; MOST_KEYS],
    // Meter values last reported to the host, and the loudest each
    // level has been since.
    reported: Box<[AtomicU64]>,
    loudest: Box<[AtomicU64]>,
    // Samples between tellings of the meters, and since the last.
    meter_every: AtomicU32,
    meter_since: AtomicU32,
    latency: AtomicU32,
    tail: AtomicU32,
    // Whether the host has said that no more blocks are coming.
    stopped: AtomicBool,
    // The scale the host last sent: the root over the steps, and 0,
    // which has no steps, for none. Kept here since the plugin is made
    // again whenever the host stops and starts it.
    scale: AtomicU32,
}

impl<P: Plugin> Class for Processor<P> {
    type Interfaces = (
        IComponent,
        IAudioProcessor,
        IProcessContextRequirements,
        IConnectionPoint,
    );
}

// When the host connects the controller, it is offered the sound to
// draw: see `connect`.
impl<P: Plugin> Processor<P> {
    // One block, in the host's singles or its doubles. Each piece of
    // input is read in full before its output is written: hosts may
    // hand the same buffer in as input and out as output.
    unsafe fn pass<T: Sample>(&self, data: &mut ProcessData) -> tresult {
        unsafe { self.read_param_changes(data.inputParameterChanges) };
        let n = data.numSamples.max(0) as usize;
        self.shared.catch_up(n);
        let ins = unsafe { channels::<T>(data.inputs, data.numInputs) };
        // The sidechains are the input buses after the first, as many
        // as the host gives of them.
        let width = (self.spec.key_in as usize).max(1);
        let given = (data.numInputs.max(1) as usize - 1).min(self.spec.keys as usize);
        let key_of = |input: usize| -> &[*mut T] {
            match input < given {
                true => unsafe { channels::<T>(data.inputs.add(1 + input), 1) },
                false => &[],
            }
        };
        let main = self.spec.info.audio_in as usize;
        let outs = unsafe { channels::<T>(data.outputs, data.numOutputs) };

        let Ok(mut slot) = self.runner.try_lock() else {
            unsafe { silence(outs, n) };
            return kResultOk;
        };
        let Some(runner) = slot.as_mut() else {
            unsafe { silence(outs, n) };
            return kResultOk;
        };

        runner.hear(&self.shared);
        if self.spec.info.midi_in {
            unsafe { self.read_played(data.inputParameterChanges, runner) };
        }
        // Notes are only for a plugin that asked for them, or one whose
        // sidechain can be made of them.
        let hears = self.spec.info.midi_in || self.spec.keys > 0;
        let notes = unsafe { ComRef::from_raw(data.inputEvents) };
        if let Some(events) = notes.filter(|_| hears) {
            for i in 0..unsafe { events.getEventCount() } {
                let mut ev: Event = unsafe { std::mem::zeroed() };
                if unsafe { events.getEvent(i, &mut ev) } != kResultOk {
                    continue;
                }
                if let Some(midi) = from_event(&ev) {
                    runner.push(midi);
                }
                if let Some(scale) = scale_of(&ev) {
                    let kept = u32::from(scale.root) << 16 | u32::from(scale.steps);
                    self.scale.store(kept, Ordering::Relaxed);
                }
            }
        }

        let mut stands = transport::read(unsafe { data.processContext.as_ref() });
        let kept = self.scale.load(Ordering::Relaxed);
        stands.scale = (kept != 0).then_some(Scale {
            root: (kept >> 16) as u8,
            steps: kept as u16,
        });

        let sink = unsafe { ComRef::from_raw(data.outputEvents) };
        let made = self.spec.info.audio_out as usize;
        T::run(
            runner,
            n,
            stands,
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
                        slice::from_raw_parts(p.add(start), into.len())
                    }),
                    None => into.fill(T::default()),
                }
            },
            |ch, start, from| {
                if let Some(&p) = outs.get(ch).filter(|p| !p.is_null()) {
                    unsafe { slice::from_raw_parts_mut(p.add(start), from.len()) }
                        .copy_from_slice(from);
                }
            },
            |midi| {
                if let (Some(sink), Some(mut ev)) = (sink.as_ref(), to_event(midi)) {
                    unsafe { sink.addEvent(&mut ev) };
                }
            },
        );
        // Channels the host has that the plugin does not make.
        unsafe { silence(outs.get(made..).unwrap_or(&[]), n) };
        if let Some(bus) = unsafe { data.outputs.as_mut() }.filter(|_| data.numOutputs > 0) {
            bus.silenceFlags = 0;
        }

        for (i, &value) in runner.meters().iter().enumerate() {
            self.shared.set_meter(i, value);
        }
        let last = n.saturating_sub(1) as i32;
        unsafe { self.report(data.outputParameterChanges, last, runner.meters(), n as u32) };
        kResultOk
    }

    // How many sidechains buses of this kind and direction include.
    fn keyed(&self, media: MediaType, input: bool) -> i32 {
        match input && media as MediaTypes == MediaTypes_::kAudio {
            true => self.spec.keys as i32,
            false => 0,
        }
    }
}

impl<P: Plugin> IConnectionPointTrait for Processor<P> {
    unsafe fn connect(&self, other: *mut IConnectionPoint) -> tresult {
        let Some(other) = (unsafe { ComRef::from_raw(other) }) else {
            return kInvalidArgument;
        };
        let _going = self.shared.calls().asked(Call::Connect, &[]);
        crate::connect::offer(&other, self.shared.scope());
        kResultOk
    }

    unsafe fn disconnect(&self, _other: *mut IConnectionPoint) -> tresult {
        let _going = self.shared.calls().asked(Call::Disconnect, &[]);
        kResultOk
    }

    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        match crate::held::says_who(message, &self.shared.scope()) {
            true => kResultOk,
            false => kResultFalse,
        }
    }
}

fn speakers(channels: u32) -> SpeakerArrangement {
    match channels {
        0 => 0,
        1 => SpeakerArr::kMono,
        _ => SpeakerArr::kStereo,
    }
}

// (channels, name) of the one bus of a kind and direction, if any.
fn bus(spec: &Spec, media: MediaTypes, input: bool) -> Option<(i32, &'static str)> {
    let info = spec.info;
    match (media, input) {
        (MediaTypes_::kAudio, true) if info.audio_in > 0 => Some((info.audio_in as i32, "Input")),
        (MediaTypes_::kAudio, false) => Some((info.audio_out as i32, "Output")),
        // Every plugin takes MIDI in, even one that plays no notes: it
        // is how a controller reaches a setting that has learned it.
        (MediaTypes_::kEvent, true) => Some((16, "MIDI In")),
        (MediaTypes_::kEvent, false) if info.midi_out => Some((16, "MIDI Out")),
        _ => None,
    }
}

impl<P: Plugin> Processor<P> {
    pub fn new() -> Self {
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
        #[cfg(windows)]
        let knock = desk.as_ref().and_then(|desk| {
            let reach = desk.reach();
            let knock = kit_webui::Knock::new(move || reach.errands())?;
            let knocker = knock.knocker();
            desk.knock_with(move || knocker.knock());
            Some(knock)
        });
        Self {
            spec,
            linking: OnceLock::new(),
            shared,
            runner: Mutex::new(None),
            songs: Keeper::new(spec, P::adopt),
            desk,
            #[cfg(windows)]
            _knock: knock,
            keep,
            arrangement: [
                AtomicU64::new(speakers(spec.info.audio_in)),
                AtomicU64::new(speakers(spec.info.audio_out)),
            ],
            key: std::array::from_fn(|_| AtomicU64::new(speakers(spec.key_in))),
            reported: spec.meters.iter().map(|_| AtomicU64::new(0)).collect(),
            loudest: spec.meters.iter().map(|_| AtomicU64::new(0)).collect(),
            meter_every: AtomicU32::new(1600),
            // Due at once: the first block tells where the meters are.
            meter_since: AtomicU32::new(u32::MAX / 2),
            latency: AtomicU32::new(0),
            scale: AtomicU32::new(0),
            tail: AtomicU32::new(0),
            stopped: AtomicBool::new(false),
        }
    }

    // The last point of each queue: a block takes one value a setting.
    // Off the audio thread: if the settings now ask for another
    // latency than the plugin was prepared with, prepares it afresh
    // for them. The audio thread, should it be running, finds the
    // runner taken and gives silence for that block.
    fn resettle(&self) {
        let Ok(mut slot) = self.runner.lock() else {
            return;
        };
        let Some(runner) = slot.as_mut() else {
            return;
        };
        runner.hear(&self.shared);
        // Not while a control is held: some hosts ask how late a
        // plugin is whenever they like, and a drag is not to be cut
        // into for it.
        if runner.unsettled() && !self.shared.scope().is_held() {
            runner.settle();
            self.latency.store(runner.latency(), Ordering::Relaxed);
            self.tail.store(runner.tail(), Ordering::Relaxed);
        }
    }

    unsafe fn read_param_changes(&self, changes: *mut IParameterChanges) {
        let Some(changes) = (unsafe { ComRef::from_raw(changes) }) else {
            return;
        };

        for i in 0..unsafe { changes.getParameterCount() } {
            let Some(queue) = (unsafe { ComRef::from_raw(changes.getParameterData(i)) }) else {
                continue;
            };
            let points = unsafe { queue.getPointCount() };
            if points == 0 {
                continue;
            }

            let (mut offset, mut value) = (0, 0.0);
            let id = unsafe { queue.getParameterId() };
            if unsafe { queue.getPoint(points - 1, &mut offset, &mut value) } != kResultTrue {
                continue;
            }
            // A MIDI controller reaches a VST3 as the parameter that
            // stands in for it: see the controller's `IMidiMapping`.
            if let Some(cc) = crate::controller::cc_of(id) {
                self.shared
                    .controller(cc, (value.clamp(0.0, 1.0) * 127.0).round() as u8);
            } else if let Some(index) = self.spec.setting_of(id) {
                self.shared.passed_on(index, value);
            }
        }
    }

    // What was played to a plugin that takes MIDI in, other than
    // notes: VST3 hands controllers, pressure and bend over as changes
    // to the parameters that stand in for them (the controller's
    // `IMidiMapping`). Each point of each becomes the MIDI it was, at
    // its own sample, and a controller still moves whatever setting
    // learned it.
    unsafe fn read_played(&self, changes: *mut IParameterChanges, runner: &mut Runner<P>) {
        let Some(changes) = (unsafe { ComRef::from_raw(changes) }) else {
            return;
        };
        for i in 0..unsafe { changes.getParameterCount() } {
            let Some(queue) = (unsafe { ComRef::from_raw(changes.getParameterData(i)) }) else {
                continue;
            };
            let id = unsafe { queue.getParameterId() };
            let Some((channel, kind)) = crate::controller::played_of(id) else {
                continue;
            };
            for point in 0..unsafe { queue.getPointCount() } {
                let (mut offset, mut value) = (0, 0.0);
                if unsafe { queue.getPoint(point, &mut offset, &mut value) } != kResultTrue {
                    continue;
                }
                let data = crate::controller::played(channel, kind, value);
                runner.push(kit::Event {
                    offset: offset.max(0) as u32,
                    data,
                });
                if kind < 128 {
                    self.shared.controller(kind, data[2]);
                }
            }
        }
    }

    // Sends each meter to the host only when it moved enough to see,
    // and each setting a MIDI controller moved, so the controller and
    // its editor show where it now is.
    unsafe fn report(
        &self,
        changes: *mut IParameterChanges,
        offset: i32,
        meters: &[f64],
        frames: u32,
    ) {
        let Some(changes) = (unsafe { ComRef::from_raw(changes) }) else {
            return;
        };

        for (i, row) in self.spec.params.iter().enumerate() {
            if self.shared.take_edit(i) == 0 {
                continue;
            }
            let mut index = 0;
            let queue = unsafe { changes.addParameterData(&row.id, &mut index) };
            if let (Some(queue), Some(value)) =
                (unsafe { ComRef::from_raw(queue) }, self.shared.value(i))
            {
                let mut point = 0;
                unsafe { queue.addPoint(offset, value, &mut point) };
            }
        }

        for ((slot, row), told) in self.loudest.iter().zip(self.spec.meters).zip(meters) {
            slot.fetch_max(row.kept(*told), Ordering::Relaxed);
        }
        // The meters, no oftener than an editor can show: the time is
        // counted in samples, so the size of the host's buffer has no
        // say in it. Once due they stay due until one has moved.
        let since = self
            .meter_since
            .load(Ordering::Relaxed)
            .saturating_add(frames);
        self.meter_since.store(since, Ordering::Relaxed);
        if since < self.meter_every.load(Ordering::Relaxed) {
            return;
        }
        let rows = self.reported.iter().zip(self.spec.meters).zip(meters);
        for (i, ((slot, row), &told)) in rows.enumerate() {
            // A parameter stops at 1: how far past it a level is goes
            // to the editor beside the host (`Scope::level`). A level is
            // the loudest since the last telling, or for a gain the
            // least, and anything else as it now is.
            let kept = self.loudest[i].swap(0, Ordering::Relaxed);
            let most = row.from_kept(kept).unwrap_or(told);
            let value = if row.is_level() { most } else { told }.clamp(0.0, 1.0);
            let last = f64::from_bits(slot.load(Ordering::Relaxed));
            let fills = value >= 1.0 && last < 1.0;
            if (value - last).abs() < METER_STEP && !fills {
                continue;
            }

            let mut index = 0;
            let queue = unsafe { changes.addParameterData(&row.id, &mut index) };
            let Some(queue) = (unsafe { ComRef::from_raw(queue) }) else {
                continue;
            };
            let mut point = 0;
            if unsafe { queue.addPoint(offset, value, &mut point) } == kResultOk {
                slot.store(value.to_bits(), Ordering::Relaxed);
                self.meter_since.store(0, Ordering::Relaxed);
            }
        }
    }
}

impl<P: Plugin> Default for Processor<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P: Plugin> IPluginBaseTrait for Processor<P> {
    unsafe fn initialize(&self, context: *mut FUnknown) -> tresult {
        let _going = self.shared.calls().asked(Call::Begin, &[]);
        if crate::held::is_copy(context) {
            self.shared.scope().links.keep_quiet();
        }
        self.shared.calls().speaks("VST3");
        if let Some(name) = crate::held::name(context) {
            self.songs.is_held_by(&name);
            self.shared.calls().is_held_by(&name);
        }
        self.linking
            .get_or_init(|| kit::link::start(&self.shared, self.spec));
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        let _going = self.shared.calls().asked(Call::End, &[]);
        kResultOk
    }
}

impl<P: Plugin> IComponentTrait for Processor<P> {
    unsafe fn getControllerClassId(&self, id: *mut TUID) -> tresult {
        let Some(id) = (unsafe { id.as_mut() }) else {
            return kInvalidArgument;
        };

        *id = class_id(self.spec.info.vst3_controller);
        kResultOk
    }

    unsafe fn setIoMode(&self, _mode: IoMode) -> tresult {
        kResultOk
    }

    unsafe fn getBusCount(&self, media: MediaType, dir: BusDirection) -> i32 {
        let input = dir as BusDirections == BusDirections_::kInput;
        let main = bus(&self.spec, media as MediaTypes, input).map_or(0, |_| 1);
        main + self.keyed(media, input)
    }

    unsafe fn getBusInfo(
        &self,
        media: MediaType,
        dir: BusDirection,
        index: i32,
        info: *mut BusInfo,
    ) -> tresult {
        let input = dir as BusDirections == BusDirections_::kInput;
        // A sidechain: an audio input after the first, marked as
        // one, which the host leaves off until something is routed
        // to it.
        let keys = self.keyed(media, input);
        if let (true, Some(info)) = (index >= 1 && index <= keys, unsafe { info.as_mut() }) {
            info.mediaType = media;
            info.direction = dir;
            let key = &self.key[index as usize - 1];
            info.channelCount = key.load(Ordering::Relaxed).count_ones() as i32;
            let name = match index {
                1 => "Sidechain",
                2 => "Sidechain 2",
                3 => "Sidechain 3",
                _ => "Sidechain 4",
            };
            copy_wstring(name, &mut info.name);
            info.busType = BusTypes_::kAux as BusType;
            info.flags = 0;
            return kResultOk;
        }
        let (Some((channels, name)), Some(info), 0) = (
            bus(&self.spec, media as MediaTypes, input),
            unsafe { info.as_mut() },
            index,
        ) else {
            return kInvalidArgument;
        };

        info.mediaType = media;
        info.direction = dir;
        // Audio buses follow the arrangement in force: one bit a speaker.
        let which = if input { 0 } else { 1 };
        info.channelCount = match media as MediaTypes {
            MediaTypes_::kAudio => {
                self.arrangement[which].load(Ordering::Relaxed).count_ones() as i32
            }
            _ => channels,
        };
        copy_wstring(name, &mut info.name);
        // An instrument that listens has no channel of its own to be
        // handed: told as a sidechain, a host offers to route one.
        let listens = input
            && media as MediaTypes == MediaTypes_::kAudio
            && self.spec.info.role == Role::Instrument;
        info.busType = match listens {
            true => BusTypes_::kAux,
            false => BusTypes_::kMain,
        } as BusType;
        info.flags = BusInfo_::BusFlags_::kDefaultActive as u32;
        kResultOk
    }

    unsafe fn getRoutingInfo(
        &self,
        _in_info: *mut RoutingInfo,
        _out_info: *mut RoutingInfo,
    ) -> tresult {
        kNotImplemented
    }

    unsafe fn activateBus(
        &self,
        media: MediaType,
        dir: BusDirection,
        index: i32,
        state: TBool,
    ) -> tresult {
        let numbers = [media, dir, index, i32::from(state)].map(f64::from);
        let _going = self.shared.calls().asked(Call::Bus, &numbers);
        kResultOk
    }

    unsafe fn setActive(&self, state: TBool) -> tresult {
        let _going = self.shared.calls().asked(Call::Active, &[f64::from(state)]);
        // A fresh start each time the host switches it on, and for
        // the settings as they are now: a host that was asked to
        // start the plugin again for a new latency does it here.
        if state != 0 {
            self.shared.start_from_unheard();
            self.resettle();
            if let Ok(mut slot) = self.runner.lock()
                && let Some(runner) = slot.as_mut()
            {
                runner.reset();
            }
        }
        kResultOk
    }

    unsafe fn setState(&self, stream: *mut IBStream) -> tresult {
        let going = self.shared.calls().asked(Call::Load, &[]);
        let Some(stream) = (unsafe { ComRef::from_raw(stream) }) else {
            return kInvalidArgument;
        };

        let bytes = match unsafe { read_all(&stream) } {
            Ok(bytes) => bytes,
            Err(rc) => return rc,
        };
        going.number(0, bytes.len() as f64);
        let Some(loaded) = state::load(&self.spec, P::adopt, &bytes) else {
            return kResultFalse;
        };
        state::take(&self.shared, &self.keep, loaded);
        if let Saved::Project(Some(song)) = context::of(&stream) {
            self.songs.told(song);
        }
        // A state may ask for another latency than the plugin is
        // running with: whoever watches is told at once, not at the
        // next block, so the controller can ask the host to start it
        // again when it is given the same state.
        if let Ok(mut slot) = self.runner.lock()
            && let Some(runner) = slot.as_mut()
        {
            runner.hear(&self.shared);
            runner.tell_latency();
        }
        kResultOk
    }

    unsafe fn getState(&self, stream: *mut IBStream) -> tresult {
        let going = self.shared.calls().asked(Call::Save, &[]);
        let Some(stream) = (unsafe { ComRef::from_raw(stream) }) else {
            return kInvalidArgument;
        };

        let mut bytes = state::save(&self.spec, &self.shared, &self.keep);
        let saved = context::of(&stream);
        // A preset is one set of settings, and what a song used is too.
        let alone = state::without_steps(&bytes);
        if saved == Saved::Other {
            bytes.clone_from(&alone);
        }
        going.number(0, bytes.len() as f64);
        going.number(1, f64::from(u8::from(saved == Saved::Other)));
        let rc = unsafe { write_all(&stream, &mut bytes) };
        if rc == kResultOk
            && let Saved::Project(song) = saved
        {
            self.songs.saved(&self.shared, song, &alone);
        }
        rc
    }
}

/// All of `bytes` into `stream`, however little it takes at a time.
///
/// A stream may take less than it is offered and say so. Writing once
/// and going by the answer alone saves a state cut short, which is
/// found out when the project is next opened.
///
/// # Safety
/// `stream` must be a live stream.
pub unsafe fn write_all(stream: &ComRef<'_, IBStream>, bytes: &mut [u8]) -> tresult {
    let mut at = 0;
    while at < bytes.len() {
        let rest = &mut bytes[at..];
        let offered = rest.len().min(i32::MAX as usize) as i32;
        let mut written = 0;
        let rc = unsafe { stream.write(rest.as_mut_ptr().cast(), offered, &mut written) };
        let took = written.clamp(0, offered) as usize;
        if rc != kResultOk || took == 0 {
            // Taking nothing and calling it success would go round
            // for ever: that is a failure too.
            return if rc == kResultOk { kResultFalse } else { rc };
        }
        at += took;
    }
    kResultOk
}

/// Everything left in `stream`, a chunk at a time.
///
/// Hosts disagree about the end of a stream. Some answer a read that
/// could not be filled with success and a short count; others call
/// that a failure, though they have handed over what there was. So
/// what a read returns is kept whatever it answers, and the stream is
/// over when a read brings nothing or fails. Treating that failure as
/// "no state" loses a whole project's settings in the second kind.
///
/// # Safety
/// `stream` must be a live stream.
pub unsafe fn read_all(stream: &ComRef<'_, IBStream>) -> Result<Vec<u8>, tresult> {
    let mut bytes = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let mut read = 0;
        let rc = unsafe { stream.read(buf.as_mut_ptr().cast(), buf.len() as i32, &mut read) };
        let got = read.clamp(0, buf.len() as i32) as usize;
        bytes.extend_from_slice(&buf[..got]);
        if rc != kResultOk || got == 0 {
            return Ok(bytes);
        }
    }
}

impl<P: Plugin> IAudioProcessorTrait for Processor<P> {
    unsafe fn setBusArrangements(
        &self,
        inputs: *mut SpeakerArrangement,
        num_ins: i32,
        outputs: *mut SpeakerArrangement,
        num_outs: i32,
    ) -> tresult {
        let numbers = [num_ins, num_outs].map(f64::from);
        let _going = self.shared.calls().asked(Call::Arrange, &numbers);
        let info = self.spec.info;
        let wants_in = i32::from(info.audio_in > 0);
        // A host may leave the sidechains out or name some or all.
        let keys = self.spec.keys as i32;
        let named = num_ins - wants_in;
        if !(0..=keys).contains(&named) || num_outs != 1 || outputs.is_null() {
            return kResultFalse;
        }
        if num_ins > 0 && inputs.is_null() {
            return kResultFalse;
        }
        // Each sidechain may be mono, as wide as built, or off.
        let key: [u64; MOST_KEYS] = std::array::from_fn(|k| match (k as i32) < named {
            true => unsafe { *inputs.add(wants_in as usize + k) },
            false => self.key[k].load(Ordering::Relaxed),
        });
        if key
            .iter()
            .any(|key| ![0, SpeakerArr::kMono, speakers(self.spec.key_in)].contains(key))
        {
            return kResultFalse;
        }

        // A mono track may feed a stereo input; the output is as built.
        let output = unsafe { *outputs };
        let input = match wants_in {
            1 => unsafe { *inputs },
            _ => 0,
        };
        let input_ok =
            wants_in == 0 || input == SpeakerArr::kMono || input == speakers(info.audio_in);
        if !input_ok || output != speakers(info.audio_out) {
            return kResultFalse;
        }
        self.arrangement[0].store(input, Ordering::Relaxed);
        self.arrangement[1].store(output, Ordering::Relaxed);
        for (held, key) in self.key.iter().zip(key) {
            held.store(key, Ordering::Relaxed);
        }
        kResultTrue
    }

    unsafe fn getBusArrangement(
        &self,
        dir: BusDirection,
        index: i32,
        arr: *mut SpeakerArrangement,
    ) -> tresult {
        let Some(arr) = (unsafe { arr.as_mut() }) else {
            return kInvalidArgument;
        };
        let input = dir as BusDirections == BusDirections_::kInput;
        if input && index >= 1 && index <= self.spec.keys as i32 {
            *arr = self.key[index as usize - 1].load(Ordering::Relaxed);
            return kResultOk;
        }
        if index != 0 {
            return kInvalidArgument;
        }

        let which = match dir as BusDirections {
            BusDirections_::kInput => 0,
            _ => 1,
        };
        *arr = self.arrangement[which].load(Ordering::Relaxed);
        kResultOk
    }

    unsafe fn canProcessSampleSize(&self, size: i32) -> tresult {
        // Singles or doubles: a host working in doubles is given its
        // sound back in doubles (`Runner::run_fine`).
        match size as SymbolicSampleSizes {
            SymbolicSampleSizes_::kSample32 | SymbolicSampleSizes_::kSample64 => kResultTrue,
            _ => kResultFalse,
        }
    }

    unsafe fn getLatencySamples(&self) -> u32 {
        // A host asked to start the plugin again for a new latency
        // may ask how late it is before it stops it, or after: either
        // way the answer is for the settings as they are now.
        self.resettle();
        let late = self.latency.load(Ordering::Relaxed);
        self.shared.calls().answered(late);
        late
    }

    unsafe fn setupProcessing(&self, setup: *mut ProcessSetup) -> tresult {
        let Some(setup) = (unsafe { setup.as_ref() }) else {
            return kInvalidArgument;
        };

        let numbers = [
            setup.sampleRate,
            f64::from(setup.maxSamplesPerBlock),
            f64::from(setup.processMode),
            f64::from(setup.symbolicSampleSize),
        ];
        let _going = self.shared.calls().asked(Call::Setup, &numbers);
        if let Some(desk) = &self.desk {
            desk.reach().errands();
        }
        let block = setup.maxSamplesPerBlock.max(1) as usize;
        let common = self.desk.as_ref().and_then(Desk::common);
        // The one before goes first: what it holds, another plugin
        // say, the new one can only have once it has let go.
        match self.runner.lock() {
            Ok(mut slot) => drop(slot.take()),
            Err(_) => return kResultFalse,
        }
        let mut runner = Runner::<P>::joined(setup.sampleRate as f32, block, common.as_ref());
        // A host says here whether it is rendering to a file, before
        // it asks how late the plugin is.
        // The settings a project was saved with may already be here:
        // the plugin is prepared for them, playing or rendering, and
        // not for its defaults.
        self.shared.start_from_unheard();
        self.shared.scope().sends.tend(&self.shared);
        let offline = setup.processMode == ProcessModes_::kOffline as i32;
        self.shared.sounding(&mut runner.params, offline);
        runner.watch(self.shared.scope());
        match offline {
            true => runner.set_rendering(true),
            false => runner.settle(),
        }
        runner.keep(self.keep.clone());
        if let Some(back) = self.desk.as_ref().and_then(Desk::back) {
            runner.send_back_to(back);
        }
        let every = (setup.sampleRate as f32 / METERS_A_SECOND) as u32;
        self.meter_every.store(every.max(1), Ordering::Relaxed);
        self.latency.store(runner.latency(), Ordering::Relaxed);
        self.tail.store(runner.tail(), Ordering::Relaxed);
        match self.runner.lock() {
            Ok(mut slot) => *slot = Some(runner),
            Err(_) => return kResultFalse,
        }
        kResultOk
    }

    // Stopped and started again, it forgets what it heard, which is
    // what the format has this for. It may be the audio thread that
    // says so, so nothing here waits.
    unsafe fn setProcessing(&self, state: TBool) -> tresult {
        let _going = self
            .shared
            .calls()
            .asked(Call::Processing, &[f64::from(state)]);
        if state == 0 {
            self.stopped.store(true, Ordering::Relaxed);
        } else if self.stopped.swap(false, Ordering::Relaxed)
            && let Ok(mut slot) = self.runner.try_lock()
            && let Some(runner) = slot.as_mut()
        {
            runner.reset();
        }
        kResultOk
    }

    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        let Some(data) = (unsafe { data.as_mut() }) else {
            return kInvalidArgument;
        };
        let calls = self.shared.calls();
        match (data.numSamples, data.processMode as ProcessModes) {
            // Settings alone, which a host may send with no sound.
            (..=0, _) => calls.over_and_over(Call::Flush, [0.0; 3]),
            (n, ProcessModes_::kOffline) => calls.block(n as usize, Sort::Rendering),
            (n, ProcessModes_::kPrefetch) => calls.block(n as usize, Sort::Ahead),
            (n, _) => calls.block(n as usize, Sort::Playing),
        }
        // The host says with every block which it is sending.
        match data.symbolicSampleSize == SymbolicSampleSizes_::kSample64 as i32 {
            true => unsafe { self.pass::<f64>(data) },
            false => unsafe { self.pass::<f32>(data) },
        }
    }

    unsafe fn getTailSamples(&self) -> u32 {
        self.tail.load(Ordering::Relaxed)
    }
}

impl<P: Plugin> IProcessContextRequirementsTrait for Processor<P> {
    unsafe fn getProcessContextRequirements(&self) -> u32 {
        transport::NEEDS
    }
}

// The first bus's channel pointers, or none when the host sent no bus.
// Singles and doubles are the same pointer under two names.
unsafe fn channels<'a, T>(buses: *mut AudioBusBuffers, count: i32) -> &'a [*mut T] {
    if count < 1 || buses.is_null() {
        return &[];
    }

    let bus = unsafe { &*buses };
    let buffers = unsafe { bus.__field0.channelBuffers32 } as *mut *mut T;
    if buffers.is_null() || bus.numChannels < 1 {
        return &[];
    }
    unsafe { slice::from_raw_parts(buffers, bus.numChannels as usize) }
}

unsafe fn silence<T: Sample>(outs: &[*mut T], n: usize) {
    outs.iter()
        .filter(|p| !p.is_null())
        .for_each(|&p| unsafe { slice::from_raw_parts_mut(p, n) }.fill(T::default()));
}
