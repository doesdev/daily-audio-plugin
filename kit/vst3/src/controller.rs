//! The host-facing side: parameter names, text and values straight
//! from the spec, and on Windows the web editor.

use crate::processor::read_all;
use crate::strings::{copy_wstring, read_wstring};
use crate::units::unit_of;
use kit::{Call, Calls, Spec, state};
use kit_webui::feed::ScopeLink;
use std::cell::{Cell, RefCell};
use std::ffi::c_char;
use std::rc::Rc;
use std::sync::Arc;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComRef};

// Settings, then meters; shared with the editor on the UI thread.
pub type Values = Rc<[Cell<f64>]>;
pub type Handler = Rc<RefCell<Option<ComPtr<IComponentHandler>>>>;

/// The first of 128 parameters that stand in for the MIDI controllers.
/// VST3 gives a plugin no controller messages: the host turns one into
/// a change of whichever parameter `IMidiMapping` names for it. These
/// are hidden and cannot be automated; the processor reads them as the
/// controllers they are.
pub const CC_PARAMS: u32 = 0x4D43_0000;

/// The controller a parameter id stands in for.
pub fn cc_of(id: u32) -> Option<u8> {
    id.checked_sub(CC_PARAMS)
        .and_then(|cc| u8::try_from(cc).ok())
        .filter(|&cc| cc < 128)
}

/// For a plugin that takes MIDI in: the first of the parameters that
/// stand in for what is played to it, one for each controller on each
/// channel, with the channel's pressure and its pitch bend after the
/// 128 controllers, as VST3 numbers them. The 128 above cannot say
/// which channel a controller came on, which is enough to move a
/// setting that learned it and not enough to hand a plugin its MIDI.
pub const PLAYED_PARAMS: u32 = CC_PARAMS + 0x1000;
/// Controllers, then pressure and bend.
pub const PLAYED_KINDS: u32 = 130;
const PRESSURE: u8 = 128;
const BEND: u8 = 129;

/// The channel and VST3's controller number a parameter id stands in
/// for, among those of a plugin that takes MIDI in.
pub fn played_of(id: u32) -> Option<(u8, u8)> {
    let at = id.checked_sub(PLAYED_PARAMS)?;
    let (channel, kind) = (at >> 8, at & 0xFF);
    (channel < 16 && kind < PLAYED_KINDS).then_some((channel as u8, kind as u8))
}

fn played_id(channel: u8, kind: u8) -> u32 {
    PLAYED_PARAMS + (u32::from(channel) << 8) + u32::from(kind)
}

/// The MIDI a host means by putting such a parameter at `norm`.
pub fn played(channel: u8, kind: u8, norm: f64) -> [u8; 3] {
    let norm = norm.clamp(0.0, 1.0);
    let seven = (norm * 127.0).round() as u8;
    match kind {
        PRESSURE => [0xD0 | channel, seven, 0],
        BEND => {
            // Fourteen bits, the middle at rest.
            let bend = (norm * 16383.0).round() as u16;
            [0xE0 | channel, (bend & 0x7F) as u8, (bend >> 7) as u8]
        }
        cc => [0xB0 | channel, cc, seven],
    }
}

/// From the editor: a control has been taken hold of, or let go. A
/// plugin is not started again for a new latency while one is held.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn hold(link: &ScopeLink, on: bool) {
    if let Some(scope) = link.borrow().as_ref() {
        scope.hold(on);
    }
}

/// From the editor: the setting at `index` has been moved to `norm`.
/// The host is told as well, and passes it on with the next block of
/// sound; until there is one, this is how it is known
/// (`kit::Unheard`).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn edited(link: &ScopeLink, index: usize, norm: f64) {
    if let Some(scope) = link.borrow().as_ref() {
        scope.unheard.edited(index, norm);
    }
}

/// On the host's own thread: if the settings now ask for another
/// latency than the processor was last prepared with, and nothing is
/// held, the host is asked to start the plugin again. It then asks
/// the processor how late it is, and the processor settles on the
/// way (`Processor::resettle`). Says so once for each new latency.
pub(crate) fn ask_restart(handler: &Handler, link: &ScopeLink) -> bool {
    let due = link
        .borrow()
        .as_ref()
        .is_some_and(|scope| scope.restart_due());
    if due && let Some(host) = handler.borrow().as_ref() {
        unsafe { host.restartComponent(RestartFlags_::kLatencyChanged) };
    }
    due
}

pub struct Controller {
    pub(crate) spec: Spec,
    // How the plugin reads a state its older build wrote.
    adopt: state::Adopt,
    values: Values,
    handler: Handler,
    // The sound, once the host has connected the processor.
    pub(crate) scope: ScopeLink,
    // Where each stand-in for a controller was last put: a host may
    // ask for it back.
    ccs: Rc<[Cell<f64>]>,
    // The same for what is played to a plugin that takes MIDI in, a
    // row of `PLAYED_KINDS` for each channel; empty for one that does
    // not.
    played: Rc<[Cell<f64>]>,
    // What the host asks of this half. It may ask before the two are
    // connected, so it is kept here and joined to the other's then.
    calls: Arc<Calls>,
    // The track the host says this is on. It may say before the
    // processor has handed its scope over, so it is kept to pass on.
    track: RefCell<String>,
    // And where that stands among its channels, from the first.
    order: Cell<Option<u32>>,
    // And the colour the host has it in, as 0xRRGGBB.
    colour: Cell<Option<u32>>,
    // How a plugin whose own side makes it later has the host asked
    // with its editor shut: the side says so from any thread, and the
    // host is only to be asked on its own.
    #[cfg(windows)]
    knock: RefCell<Option<kit_webui::Knock>>,
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.stop_hearing();
    }
}

impl Class for Controller {
    type Interfaces = (
        IEditController,
        IConnectionPoint,
        IMidiMapping,
        IUnitInfo,
        ChannelContext::IInfoListener,
    );
}

// The host says which channel the plugin sits on, and again whenever
// that changes: its name is how linking tells instances apart.
impl ChannelContext::IInfoListenerTrait for Controller {
    unsafe fn setChannelContextInfos(&self, list: *mut IAttributeList) -> tresult {
        let Some(list) = (unsafe { ComRef::from_raw(list) }) else {
            return kInvalidArgument;
        };
        let mut name = [0 as TChar; 256];
        let size = std::mem::size_of_val(&name) as uint32;
        let got =
            unsafe { list.getString(ChannelContext::kChannelNameKey, name.as_mut_ptr(), size) };
        // A change that is not to the name leaves the name as it was.
        if got == kResultOk {
            // Whatever the host wrote, it ends inside the buffer.
            name[255] = 0;
            let track = unsafe { read_wstring(name.as_ptr()) }.unwrap_or_default();
            *self.track.borrow_mut() = track;
            self.tell_track();
        }
        let mut at: int64 = 0;
        if unsafe { list.getInt(ChannelContext::kChannelIndexKey, &mut at) } == kResultOk {
            // Counted from one, as the format has it.
            let at = u32::try_from(at).ok().map(|at| at.saturating_sub(1));
            self.order.set(at);
            self.tell_track();
        }
        let mut colour: int64 = 0;
        if unsafe { list.getInt(ChannelContext::kChannelColorKey, &mut colour) } == kResultOk {
            // How see-through it is comes first, and is not wanted.
            self.colour.set(Some(colour as u32 & 0xFF_FF_FF));
            self.tell_track();
        }
        kResultOk
    }
}

impl IMidiMappingTrait for Controller {
    unsafe fn getMidiControllerAssignment(
        &self,
        bus: i32,
        channel: i16,
        controller: CtrlNumber,
        id: *mut ParamID,
    ) -> tresult {
        let kind = u8::try_from(controller).ok();
        let channel = u8::try_from(channel).ok().filter(|&ch| ch < 16);
        let (0, Some(kind), Some(id)) = (bus, kind, unsafe { id.as_mut() }) else {
            return kResultFalse;
        };
        // A plugin that takes MIDI in is handed what is played, with
        // its channel; any other only has settings that may have
        // learned a controller, whatever channel it comes on.
        *id = match (self.played.is_empty(), channel) {
            (false, Some(channel)) if u32::from(kind) < PLAYED_KINDS => played_id(channel, kind),
            (true, _) if kind < 128 => CC_PARAMS + u32::from(kind),
            _ => return kResultFalse,
        };
        kResultTrue
    }
}

// The processor offers its scope when the host connects the two; all
// the controller does is take it.
impl IConnectionPointTrait for Controller {
    unsafe fn connect(&self, _other: *mut IConnectionPoint) -> tresult {
        let _going = self.calls.asked(Call::Connect, &[]);
        kResultOk
    }

    unsafe fn disconnect(&self, _other: *mut IConnectionPoint) -> tresult {
        let _going = self.calls.asked(Call::Disconnect, &[]);
        kResultOk
    }

    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        match crate::connect::accept(message) {
            Some(scope) => {
                self.stop_hearing();
                scope.calls.join(self.calls.clone());
                *self.scope.borrow_mut() = Some(scope);
                self.tell_track();
                self.hear_of_later();
                kResultOk
            }
            None => kResultFalse,
        }
    }
}

impl Controller {
    // Passes the track's name to where linking reads it, once there
    // is both a name and a scope to put it in.
    fn tell_track(&self) {
        if let (Some(at), Some(scope)) = (self.order.get(), self.scope.borrow().as_ref()) {
            scope.links.set_order(Some(at));
        }
        if let (Some(rgb), Some(scope)) = (self.colour.get(), self.scope.borrow().as_ref()) {
            scope.links.set_colour(Some(rgb));
        }
        let track = self.track.borrow();
        if let (false, Some(scope)) = (track.is_empty(), self.scope.borrow().as_ref()) {
            scope.links.set_track(&track);
        }
    }

    // From when the scope is here: only a plugin with a side, or one
    // that waits for what another sends it, can be later for any other
    // reason than a setting.
    fn hear_of_later(&self) {
        #[cfg(windows)]
        let may = |s: &&std::sync::Arc<kit::Scope>| s.side().is_some() || self.spec.keys > 0;
        #[cfg(windows)]
        if let Some(scope) = self.scope.borrow().as_ref().filter(may) {
            let (handler, link) = (self.handler.clone(), self.scope.clone());
            let knock = kit_webui::Knock::new(move || {
                ask_restart(&handler, &link);
            });
            if let Some(knocker) = knock.as_ref().map(kit_webui::Knock::knocker) {
                scope.on_later(Some(std::sync::Arc::new(move |_: &kit::Scope| {
                    knocker.knock()
                })));
            }
            *self.knock.borrow_mut() = knock;
        }
    }

    fn stop_hearing(&self) {
        #[cfg(windows)]
        if self.knock.borrow_mut().take().is_some()
            && let Some(scope) = self.scope.borrow().as_ref()
        {
            scope.on_later(None);
        }
    }

    pub fn new(spec: Spec, adopt: state::Adopt) -> Self {
        let values = spec
            .rows()
            .map(|p| Cell::new(p.default_norm()))
            .collect::<Vec<_>>();
        Self {
            spec,
            adopt,
            values: values.into(),
            handler: Rc::default(),
            scope: Rc::default(),
            ccs: (0..128).map(|_| Cell::new(0.0)).collect(),
            played: match spec.info.midi_in {
                true => (0..16 * PLAYED_KINDS)
                    .map(|at| Cell::new(rest(at % PLAYED_KINDS)))
                    .collect(),
                false => Rc::new([]),
            },
            calls: Arc::default(),
            track: RefCell::default(),
            order: Cell::new(None),
            colour: Cell::new(None),
            #[cfg(windows)]
            knock: RefCell::default(),
        }
    }

    fn cell(&self, id: u32) -> Option<&Cell<f64>> {
        if let Some((channel, kind)) = played_of(id) {
            let at = usize::from(channel) * PLAYED_KINDS as usize + usize::from(kind);
            return self.played.get(at);
        }
        match cc_of(id) {
            Some(cc) => self.ccs.get(usize::from(cc)),
            None => self.spec.index_of(id).and_then(|i| self.values.get(i)),
        }
    }

    // Whether `id` stands in for something played, of either kind.
    fn stands_in(&self, id: u32) -> bool {
        cc_of(id).is_some() || (played_of(id).is_some() && !self.played.is_empty())
    }
}

// Where a stand-in rests: a pitch bend in the middle, the rest at 0.
fn rest(kind: u32) -> f64 {
    if kind == u32::from(BEND) { 0.5 } else { 0.0 }
}

impl IPluginBaseTrait for Controller {
    unsafe fn initialize(&self, _context: *mut FUnknown) -> tresult {
        let _going = self.calls.asked(Call::Begin, &[]);
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        let _going = self.calls.asked(Call::End, &[]);
        self.stop_hearing();
        self.handler.borrow_mut().take();
        kResultOk
    }
}

impl IEditControllerTrait for Controller {
    // The processor saved the values; mirror them here.
    unsafe fn setComponentState(&self, stream: *mut IBStream) -> tresult {
        let going = self.calls.asked(Call::LoadShown, &[]);
        let Some(stream) = (unsafe { ComRef::from_raw(stream) }) else {
            return kInvalidArgument;
        };

        let bytes = match unsafe { read_all(&stream) } {
            Ok(bytes) => bytes,
            Err(rc) => return rc,
        };
        going.number(0, bytes.len() as f64);
        // Read as the processor reads it, an older build's state
        // included, or the two would show different settings.
        let Some(loaded) = state::load(&self.spec, self.adopt, &bytes) else {
            return kResultFalse;
        };
        self.values
            .iter()
            .zip(loaded.values)
            .for_each(|(cell, v)| cell.set(v));
        // The processor has had the same state already: if it wants
        // another latency for it, this is where the host is asked.
        ask_restart(&self.handler, &self.scope);
        kResultOk
    }

    unsafe fn setState(&self, _state: *mut IBStream) -> tresult {
        kResultOk
    }

    unsafe fn getState(&self, _state: *mut IBStream) -> tresult {
        kResultOk
    }

    unsafe fn getParameterCount(&self) -> i32 {
        (self.spec.total() + 128 + self.played.len()) as i32
    }

    unsafe fn getParameterInfo(&self, index: i32, info: *mut ParameterInfo) -> tresult {
        let at = usize::try_from(index).ok();
        let Some(info) = (unsafe { info.as_mut() }) else {
            return kInvalidArgument;
        };
        // After the plugin's own: the stand-ins for the controllers.
        let cc = at
            .and_then(|i| i.checked_sub(self.spec.total()))
            .filter(|&cc| cc < 128);
        if let Some(cc) = cc {
            info.id = CC_PARAMS + cc as u32;
            copy_wstring(&format!("MIDI CC {cc}"), &mut info.title);
            copy_wstring(&format!("CC {cc}"), &mut info.shortTitle);
            copy_wstring("", &mut info.units);
            info.stepCount = 0;
            info.defaultNormalizedValue = 0.0;
            info.unitId = 0;
            info.flags = ParameterInfo_::ParameterFlags_::kIsHidden as i32;
            return kResultOk;
        }
        // After those, for a plugin that takes MIDI in: what is
        // played, channel by channel.
        let played = at
            .and_then(|i| i.checked_sub(self.spec.total() + 128))
            .filter(|&i| i < self.played.len());
        if let Some(i) = played {
            let (channel, kind) = (i as u32 / PLAYED_KINDS, i as u32 % PLAYED_KINDS);
            let what = match kind as u8 {
                PRESSURE => "Pressure".to_string(),
                BEND => "Bend".to_string(),
                cc => format!("CC {cc}"),
            };
            info.id = played_id(channel as u8, kind as u8);
            copy_wstring(&format!("MIDI {} {what}", channel + 1), &mut info.title);
            copy_wstring(&what, &mut info.shortTitle);
            copy_wstring("", &mut info.units);
            info.stepCount = 0;
            info.defaultNormalizedValue = rest(kind);
            info.unitId = 0;
            info.flags = ParameterInfo_::ParameterFlags_::kIsHidden as i32;
            return kResultOk;
        }
        let Some(p) = at.and_then(|i| self.spec.row(i)) else {
            return kInvalidArgument;
        };

        info.id = p.id;
        copy_wstring(p.title, &mut info.title);
        copy_wstring(p.short, &mut info.shortTitle);
        copy_wstring("", &mut info.units);
        info.stepCount = p.steps();
        info.defaultNormalizedValue = p.default_norm();
        info.unitId = unit_of(&p.path());
        use ParameterInfo_::ParameterFlags_::{kCanAutomate, kIsBypass, kIsList, kIsReadOnly};
        info.flags = match (p.read_only(), p.is_list()) {
            (true, _) => kIsReadOnly as i32,
            // The host's own bypass button and the plugin's are then one.
            (false, true) if p.is_bypass() => (kCanAutomate | kIsList | kIsBypass) as i32,
            (false, true) => (kCanAutomate | kIsList) as i32,
            (false, false) => kCanAutomate as i32,
        };
        kResultOk
    }

    unsafe fn getParamStringByValue(&self, id: u32, norm: f64, string: *mut String128) -> tresult {
        let Some(out) = (unsafe { string.as_mut() }) else {
            return kInvalidArgument;
        };
        if self.stands_in(id) {
            copy_wstring(&format!("{:.0}", norm.clamp(0.0, 1.0) * 127.0), out);
            return kResultOk;
        }
        let Some(p) = self.spec.by_id(id) else {
            return kInvalidArgument;
        };

        copy_wstring(&p.display(norm), out);
        kResultOk
    }

    unsafe fn getParamValueByString(&self, id: u32, string: *mut TChar, norm: *mut f64) -> tresult {
        let Some(p) = self.spec.by_id(id) else {
            return kInvalidArgument;
        };
        let parsed = unsafe { read_wstring(string) }.and_then(|text| p.parse(&text));
        let (Some(value), Some(norm)) = (parsed, unsafe { norm.as_mut() }) else {
            return kResultFalse;
        };

        *norm = value;
        kResultOk
    }

    unsafe fn normalizedParamToPlain(&self, id: u32, norm: f64) -> f64 {
        match self.stands_in(id) {
            true => norm,
            false => self.spec.by_id(id).map_or(0.0, |p| p.plain(norm)),
        }
    }

    unsafe fn plainParamToNormalized(&self, id: u32, plain: f64) -> f64 {
        match self.stands_in(id) {
            true => plain,
            false => self.spec.by_id(id).map_or(0.0, |p| p.normalized(plain)),
        }
    }

    unsafe fn getParamNormalized(&self, id: u32) -> f64 {
        self.cell(id).map_or(0.0, Cell::get)
    }

    unsafe fn setParamNormalized(&self, id: u32, value: f64) -> tresult {
        let Some(cell) = self.cell(id) else {
            return kInvalidArgument;
        };

        cell.set(value.clamp(0.0, 1.0));
        // A host with no sound running may never tell the processor.
        if let (Some(index), Some(scope)) = (self.spec.setting_of(id), self.scope.borrow().as_ref())
        {
            scope.unheard.told(index, value);
        }
        // A host playing automation with the editor shut says so
        // here, on its own thread: the moment to ask it to start the
        // plugin again if the latency is to change.
        ask_restart(&self.handler, &self.scope);
        kResultOk
    }

    unsafe fn setComponentHandler(&self, handler: *mut IComponentHandler) -> tresult {
        *self.handler.borrow_mut() = unsafe { ComRef::from_raw(handler) }.map(|h| h.to_com_ptr());
        kResultOk
    }

    #[cfg(windows)]
    unsafe fn createView(&self, name: *const c_char) -> *mut IPlugView {
        let editor =
            !name.is_null() && unsafe { std::ffi::CStr::from_ptr(name) }.to_bytes() == b"editor";
        if !editor {
            return std::ptr::null_mut();
        }

        let _going = self.calls.asked(Call::Editor, &[]);
        crate::editor::Editor::create(
            self.spec,
            self.adopt,
            self.values.clone(),
            self.handler.clone(),
            self.scope.clone(),
            self.calls.clone(),
        )
    }

    #[cfg(not(windows))]
    unsafe fn createView(&self, _name: *const c_char) -> *mut IPlugView {
        std::ptr::null_mut()
    }
}
