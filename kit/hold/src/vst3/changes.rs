//! What a held VST3 is told of its settings and its notes in a block,
//! and what it says of its own. All of it is made when it is started:
//! the format has each setting that moves be an object with a list of
//! its own, and a block makes none.

use crate::runs::{Notes, let_go, struck};
use ::vst3::Steinberg::Vst::ControllerNumbers_::{
    kAfterTouch as AFTERTOUCH, kCtrlPolyPressure as POLY_PRESSURE,
    kCtrlProgramChange as PROGRAM_CHANGE, kPitchBend as PITCH_BEND,
};
use ::vst3::Steinberg::Vst::*;
use ::vst3::Steinberg::*;
use ::vst3::{Class, ComPtr, ComWrapper, Interface};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Where a setting goes, and at which sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub id: u32,
    pub at: i32,
    pub value: f64,
}

/// An object, and the way a plugin is handed it.
pub struct Object<C: Class, I: Interface> {
    is: ComWrapper<C>,
    ptr: ComPtr<I>,
}

impl<C: Class, I: Interface> Object<C, I> {
    fn new(is: ComWrapper<C>) -> Self {
        let ptr = is.to_com_ptr().expect("it is one");
        Self { is, ptr }
    }

    pub fn as_ptr(&self) -> *mut I {
        self.ptr.as_ptr()
    }
}

impl<C: Class, I: Interface> std::ops::Deref for Object<C, I> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.is
    }
}

type Points = Rc<RefCell<Vec<Point>>>;

// The points of one setting, which are together among all of them.
struct Queue {
    points: Points,
    from: Cell<usize>,
    count: Cell<usize>,
}

impl Class for Queue {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for Queue {
    unsafe fn getParameterId(&self) -> ParamID {
        let points = self.points.borrow();
        points.get(self.from.get()).map_or(kNoParamId, |p| p.id)
    }

    unsafe fn getPointCount(&self) -> i32 {
        self.count.get() as i32
    }

    unsafe fn getPoint(&self, index: i32, at: *mut i32, value: *mut ParamValue) -> tresult {
        let points = self.points.borrow();
        let index = usize::try_from(index)
            .ok()
            .filter(|k| *k < self.count.get());
        let point = index.and_then(|k| points.get(self.from.get() + k));
        let (Some(point), Some(at), Some(value)) =
            (point, unsafe { at.as_mut() }, unsafe { value.as_mut() })
        else {
            return kInvalidArgument;
        };
        (*at, *value) = (point.at, point.value);
        kResultOk
    }

    unsafe fn addPoint(&self, _at: i32, _value: ParamValue, _index: *mut i32) -> tresult {
        kResultFalse
    }
}

/// What a plugin is told in a block.
pub struct Told {
    points: Points,
    queues: Vec<Object<Queue, IParamValueQueue>>,
    used: Cell<usize>,
}

impl Told {
    pub fn new(most: usize) -> Object<Self, IParameterChanges> {
        let points: Points = Rc::new(RefCell::new(Vec::with_capacity(most)));
        let queue = |_| {
            Object::new(ComWrapper::new(Queue {
                points: points.clone(),
                from: Cell::new(0),
                count: Cell::new(0),
            }))
        };
        Object::new(ComWrapper::new(Self {
            queues: (0..most).map(queue).collect(),
            used: Cell::new(0),
            points,
        }))
    }

    /// In after all of that setting that are not later. `false` where
    /// there is no more room.
    pub fn tell(&self, one: Point) -> bool {
        let mut points = self.points.borrow_mut();
        if points.len() == points.capacity() {
            return false;
        }
        let at = points.partition_point(|p| (p.id, p.at) <= (one.id, one.at));
        points.insert(at, one);
        true
    }

    pub fn room(&self) -> usize {
        let points = self.points.borrow();
        points.capacity() - points.len()
    }

    /// Gives each setting its own points, none past the end of a block
    /// of `frames`.
    pub fn deal(&self, frames: usize) {
        let last = frames.saturating_sub(1) as i32;
        let mut points = self.points.borrow_mut();
        let mut used = 0;
        for k in 0..points.len() {
            points[k].at = points[k].at.min(last);
            if k == 0 || points[k].id != points[k - 1].id {
                self.queues[used].from.set(k);
                self.queues[used].count.set(0);
                used += 1;
            }
            let count = &self.queues[used - 1].count;
            count.set(count.get() + 1);
        }
        self.used.set(used);
    }

    pub fn clear(&self) {
        self.points.borrow_mut().clear();
        self.used.set(0);
    }
}

impl Class for Told {
    type Interfaces = (IParameterChanges,);
}

impl IParameterChangesTrait for Told {
    unsafe fn getParameterCount(&self) -> i32 {
        self.used.get() as i32
    }

    unsafe fn getParameterData(&self, index: i32) -> *mut IParamValueQueue {
        let used = &self.queues[..self.used.get()];
        let queue = usize::try_from(index).ok().and_then(|k| used.get(k));
        queue.map_or(std::ptr::null_mut(), |queue| queue.as_ptr())
    }

    unsafe fn addParameterData(
        &self,
        _id: *const ParamID,
        _index: *mut i32,
    ) -> *mut IParamValueQueue {
        std::ptr::null_mut()
    }
}

// Where one setting ended a block, as the plugin says it.
#[derive(Default)]
struct Last {
    id: Cell<u32>,
    point: Cell<Option<(i32, f64)>>,
}

impl Class for Last {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for Last {
    unsafe fn getParameterId(&self) -> ParamID {
        self.id.get()
    }

    unsafe fn getPointCount(&self) -> i32 {
        i32::from(self.point.get().is_some())
    }

    unsafe fn getPoint(&self, index: i32, at: *mut i32, value: *mut ParamValue) -> tresult {
        let (0, Some(point), Some(at), Some(value)) =
            (index, self.point.get(), unsafe { at.as_mut() }, unsafe {
                value.as_mut()
            })
        else {
            return kInvalidArgument;
        };
        (*at, *value) = point;
        kResultOk
    }

    // Only where it ended is of any use to whoever shows it.
    unsafe fn addPoint(&self, at: i32, value: ParamValue, index: *mut i32) -> tresult {
        if self.point.get().is_none_or(|(was, _)| was <= at) {
            self.point.set(Some((at, value)));
        }
        if let Some(index) = unsafe { index.as_mut() } {
            *index = 0;
        }
        kResultOk
    }
}

/// What a plugin says it has moved in a block.
pub struct Said {
    all: Vec<Object<Last, IParamValueQueue>>,
    used: Cell<usize>,
}

impl Said {
    pub fn new(most: usize) -> Object<Self, IParameterChanges> {
        let one = |_| Object::new(ComWrapper::new(Last::default()));
        Object::new(ComWrapper::new(Self {
            all: (0..most).map(one).collect(),
            used: Cell::new(0),
        }))
    }

    pub fn clear(&self) {
        self.used.set(0);
    }

    pub fn all(&self) -> impl Iterator<Item = (u32, f64)> {
        let used = self.all[..self.used.get()].iter();
        used.filter_map(|one| Some((one.id.get(), one.point.get()?.1)))
    }
}

impl Class for Said {
    type Interfaces = (IParameterChanges,);
}

impl IParameterChangesTrait for Said {
    unsafe fn getParameterCount(&self) -> i32 {
        self.used.get() as i32
    }

    unsafe fn getParameterData(&self, index: i32) -> *mut IParamValueQueue {
        let used = &self.all[..self.used.get()];
        let one = usize::try_from(index).ok().and_then(|k| used.get(k));
        one.map_or(std::ptr::null_mut(), |one| one.as_ptr())
    }

    unsafe fn addParameterData(
        &self,
        id: *const ParamID,
        index: *mut i32,
    ) -> *mut IParamValueQueue {
        let Some(id) = (unsafe { id.as_ref() }) else {
            return std::ptr::null_mut();
        };
        // One asked for again before the next is the same one: some ask
        // for each point.
        let used = self.used.get();
        let again = used.checked_sub(1).filter(|k| self.all[*k].id.get() == *id);
        let at = again.unwrap_or(used);
        let Some(one) = self.all.get(at) else {
            return std::ptr::null_mut();
        };
        if again.is_none() {
            one.id.set(*id);
            one.point.set(None);
            self.used.set(used + 1);
        }
        if let Some(index) = unsafe { index.as_mut() } {
            *index = at as i32;
        }
        one.as_ptr()
    }
}

/// The notes of a block, going in.
pub struct Going(RefCell<Vec<Event>>);

impl Going {
    pub fn new(most: usize) -> Object<Self, IEventList> {
        Object::new(ComWrapper::new(Self(RefCell::new(Vec::with_capacity(
            most,
        )))))
    }

    pub fn tell(&self, one: Event) -> bool {
        let mut all = self.0.borrow_mut();
        if all.len() == all.capacity() {
            return false;
        }
        let at = all.partition_point(|e| e.sampleOffset <= one.sampleOffset);
        all.insert(at, one);
        true
    }

    pub fn within(&self, frames: usize) {
        let last = frames.saturating_sub(1) as i32;
        let mut all = self.0.borrow_mut();
        all.iter_mut()
            .for_each(|e| e.sampleOffset = e.sampleOffset.min(last));
    }

    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}

impl Class for Going {
    type Interfaces = (IEventList,);
}

impl IEventListTrait for Going {
    unsafe fn getEventCount(&self) -> i32 {
        self.0.borrow().len() as i32
    }

    unsafe fn getEvent(&self, index: i32, into: *mut Event) -> tresult {
        let all = self.0.borrow();
        let one = usize::try_from(index).ok().and_then(|k| all.get(k));
        match (one, unsafe { into.as_mut() }) {
            (Some(one), Some(into)) => {
                *into = *one;
                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn addEvent(&self, _one: *mut Event) -> tresult {
        kResultFalse
    }
}

/// And what it plays of its own.
pub struct Played(RefCell<Notes>);

impl Played {
    pub fn new() -> Object<Self, IEventList> {
        Object::new(ComWrapper::new(Self(RefCell::new(Notes::new()))))
    }

    /// What it played in a block of `frames`, put in `into` in place of
    /// what was there.
    pub fn take(&self, frames: usize, into: &mut Notes) {
        std::mem::swap(&mut *self.0.borrow_mut(), into);
        self.0.borrow_mut().clear();
        into.within(frames);
    }
}

// One as a keyboard would send it, or `None` for what no keyboard does.
fn as_sent(one: &Event) -> Option<[u8; 3]> {
    use Event_::EventTypes_::*;
    let body = &one.__field0;
    let seven = |x: i8| x as u8 & 0x7F;
    // Safety: which of them it is is what its kind says.
    Some(match u32::from(one.r#type) {
        kind if kind == kNoteOnEvent as u32 => {
            let on = unsafe { body.noteOn };
            struck(on.channel, on.pitch, f64::from(on.velocity))
        }
        kind if kind == kNoteOffEvent as u32 => {
            let off = unsafe { body.noteOff };
            let_go(off.channel, off.pitch.max(0), f64::from(off.velocity))
        }
        kind if kind == kPolyPressureEvent as u32 => {
            let press = unsafe { body.polyPressure };
            let [status, key, hard] =
                let_go(press.channel, press.pitch.max(0), f64::from(press.pressure));
            [status & 0x0F | 0xA0, key, hard]
        }
        kind if kind == kLegacyMIDICCOutEvent as u32 => {
            let moved = unsafe { body.midiCCOut };
            let on = moved.channel as u8 & 15;
            let (first, second) = (seven(moved.value), seven(moved.value2));
            match ControllerNumbers::from(moved.controlNumber) {
                AFTERTOUCH => [0xD0 | on, first, 0],
                PITCH_BEND => [0xE0 | on, first, second],
                PROGRAM_CHANGE => [0xC0 | on, first, 0],
                POLY_PRESSURE => [0xA0 | on, first, second],
                0..128 => [0xB0 | on, moved.controlNumber, first],
                _ => return None,
            }
        }
        _ => return None,
    })
}

impl Class for Played {
    type Interfaces = (IEventList,);
}

impl IEventListTrait for Played {
    unsafe fn getEventCount(&self) -> i32 {
        0
    }

    unsafe fn getEvent(&self, _index: i32, _into: *mut Event) -> tresult {
        kInvalidArgument
    }

    unsafe fn addEvent(&self, one: *mut Event) -> tresult {
        let Some(one) = (unsafe { one.as_ref() }) else {
            return kInvalidArgument;
        };
        let at = one.sampleOffset.max(0) as u32;
        let room = as_sent(one).is_none_or(|data| self.0.borrow_mut().add(at, data));
        if room { kResultOk } else { kResultFalse }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_plugin_plays_is_what_a_keyboard_would_have_sent() {
        use Event_::EventTypes_::*;
        let moved = |channel, number: i32, value, value2| Event__type0 {
            midiCCOut: LegacyMIDICCOutEvent {
                controlNumber: number as u8,
                channel,
                value,
                value2,
            },
        };
        let on = |velocity| Event__type0 {
            noteOn: NoteOnEvent {
                channel: 3,
                pitch: 61,
                tuning: 0.0,
                velocity,
                length: 0,
                noteId: -1,
            },
        };
        let off = Event__type0 {
            noteOff: NoteOffEvent {
                channel: 3,
                pitch: 61,
                velocity: 1.0,
                noteId: -1,
                tuning: 0.0,
            },
        };
        let press = Event__type0 {
            polyPressure: PolyPressureEvent {
                channel: 3,
                pitch: 61,
                pressure: 0.0,
                noteId: -1,
            },
        };
        let mut into = Notes::new();
        let played = Played::new();
        for (kind, body, wanted) in [
            (kNoteOnEvent, on(1.0), Some([0x93, 61, 127])),
            (kNoteOnEvent, on(0.0), Some([0x93, 61, 1])),
            (kNoteOffEvent, off, Some([0x83, 61, 127])),
            (kPolyPressureEvent, press, Some([0xA3, 61, 0])),
            (
                kLegacyMIDICCOutEvent,
                moved(2, 7, 90, 0),
                Some([0xB2, 7, 90]),
            ),
            (
                kLegacyMIDICCOutEvent,
                moved(2, PITCH_BEND as i32, 1, 64),
                Some([0xE2, 1, 64]),
            ),
            (
                kLegacyMIDICCOutEvent,
                moved(2, AFTERTOUCH as i32, 5, 0),
                Some([0xD2, 5, 0]),
            ),
            (
                kLegacyMIDICCOutEvent,
                moved(2, PROGRAM_CHANGE as i32, 5, 0),
                Some([0xC2, 5, 0]),
            ),
            (kLegacyMIDICCOutEvent, moved(2, 132, 5, 0), None),
            (kDataEvent, on(1.0), None),
        ] {
            let mut one = Event {
                busIndex: 0,
                sampleOffset: 900,
                ppqPosition: 0.0,
                flags: 0,
                r#type: kind as u16,
                __field0: body,
            };
            assert_eq!(unsafe { played.addEvent(&mut one) }, kResultOk);
            played.take(64, &mut into);
            let got = into.all().first().map(|note| (note.at, note.data));
            assert_eq!(got, wanted.map(|data| (63, data)), "{kind}");
        }
        played.take(64, &mut into);
        assert!(into.all().is_empty(), "and only once");
    }

    fn read(told: &Object<Told, IParameterChanges>) -> Vec<(u32, Vec<(i32, f64)>)> {
        let queue = |k| unsafe { ::vst3::ComRef::from_raw(told.getParameterData(k)) }.unwrap();
        let point = |q: &::vst3::ComRef<IParamValueQueue>, k| {
            let (mut at, mut value) = (0, 0.0);
            assert_eq!(unsafe { q.getPoint(k, &mut at, &mut value) }, kResultOk);
            (at, value)
        };
        (0..unsafe { told.getParameterCount() })
            .map(|k| {
                let q = queue(k);
                let count = unsafe { q.getPointCount() };
                let points = (0..count).map(|k| point(&q, k)).collect();
                (unsafe { q.getParameterId() }, points)
            })
            .collect()
    }

    #[test]
    fn each_setting_is_told_its_own_moves_in_the_order_they_happen() {
        let told = Told::new(5);
        let all = [
            (7, 90, 0.1),
            (3, 5, 0.2),
            (7, 10, 0.3),
            (7, 10, 0.4),
            (3, 900, 0.5),
        ];
        for (id, at, value) in all {
            assert!(told.tell(Point { id, at, value }));
        }
        let one_more = Point {
            id: 1,
            at: 0,
            value: 0.0,
        };
        assert!(!told.tell(one_more), "there is no more room");
        told.deal(128);
        let wanted = [
            (3, vec![(5, 0.2), (127, 0.5)]),
            (7, vec![(10, 0.3), (10, 0.4), (90, 0.1)]),
        ];
        assert_eq!(read(&told), wanted);
        told.clear();
        told.deal(128);
        assert!(read(&told).is_empty(), "and only once");
    }

    #[test]
    fn what_a_plugin_says_it_moved_is_where_it_ended() {
        let said = Said::new(2);
        let say = |id: u32, at, value| {
            let queue = unsafe { said.addParameterData(&id, std::ptr::null_mut()) };
            let queue = unsafe { ::vst3::ComRef::from_raw(queue) }?;
            unsafe { queue.addPoint(at, value, std::ptr::null_mut()) };
            Some(())
        };
        say(4, 50, 0.5).unwrap();
        say(4, 20, 0.2).unwrap();
        say(9, 0, 0.9).unwrap();
        assert_eq!(say(5, 0, 0.0), None, "there is no more room");
        assert_eq!(said.all().collect::<Vec<_>>(), [(4, 0.5), (9, 0.9)]);
        said.clear();
        assert_eq!(said.all().count(), 0);
    }
}
