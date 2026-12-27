//! What one of ours does for a host of ours that a VST3 has no words
//! for, and what any host may ask of it when it stops and starts it.

// The SDK's enums are i32 on Windows and u32 elsewhere.
#![allow(clippy::unnecessary_cast)]

use kit::{Block, Info, Param, Plugin, Role, range};
use kit_vst3::held::{COPY, UID, WHO};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_void};
use std::time::{Duration, Instant};
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper, Interface};

// Half of what it hears and half of what it gave last.
struct Smooth([f32; 2]);

impl Plugin for Smooth {
    const INFO: &'static Info = &Info {
        name: "Smooth",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Smoother",
        version: "0.1.0",
        clap_id: "dev.kit.smooth",
        vst3_processor: [0x1111_0201, 0x2222_0202, 0x3333_0203, 0x4444_0204],
        vst3_controller: [0x5555_0205, 0x6666_0206, 0x7777_0207, 0x8888_0208],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(1, "gain", "Gain", "", (0.0, 2.0, 1.0), "")];

    fn new() -> Self {
        Self([0.0; 2])
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn reset(&mut self) {
        self.0 = [0.0; 2];
    }

    fn process(&mut self, block: &mut Block) {
        for (ch, before) in self.0.iter_mut().enumerate() {
            let (input, output) = block.io(ch);
            for (o, i) in output.iter_mut().zip(input) {
                *before = 0.5 * *before + 0.5 * i;
                *o = *before;
            }
        }
    }
}

// A message, and the list of what is in it.
struct Slip {
    id: CString,
    ints: RefCell<HashMap<CString, i64>>,
    list: Cell<*mut IAttributeList>,
}

impl Class for Slip {
    type Interfaces = (IMessage, IAttributeList);
}

impl IMessageTrait for Slip {
    unsafe fn getMessageID(&self) -> FIDString {
        self.id.as_ptr()
    }

    unsafe fn setMessageID(&self, _id: FIDString) {}

    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.list.get()
    }
}

impl IAttributeListTrait for Slip {
    unsafe fn setInt(&self, id: IAttributeList_::AttrID, value: int64) -> tresult {
        let id = unsafe { CStr::from_ptr(id) }.to_owned();
        self.ints.borrow_mut().insert(id, value);
        kResultOk
    }

    unsafe fn getInt(&self, _: IAttributeList_::AttrID, _: *mut int64) -> tresult {
        kResultFalse
    }

    unsafe fn setFloat(&self, _: IAttributeList_::AttrID, _: f64) -> tresult {
        kResultFalse
    }

    unsafe fn getFloat(&self, _: IAttributeList_::AttrID, _: *mut f64) -> tresult {
        kResultFalse
    }

    unsafe fn setString(&self, _: IAttributeList_::AttrID, _: *const TChar) -> tresult {
        kResultFalse
    }

    unsafe fn getString(&self, _: IAttributeList_::AttrID, _: *mut TChar, _: uint32) -> tresult {
        kResultFalse
    }

    unsafe fn setBinary(&self, _: IAttributeList_::AttrID, _: *const c_void, _: uint32) -> tresult {
        kResultFalse
    }

    unsafe fn getBinary(
        &self,
        _: IAttributeList_::AttrID,
        _: *mut *const c_void,
        _: *mut uint32,
    ) -> tresult {
        kResultFalse
    }
}

fn slip(id: &CStr) -> ComWrapper<Slip> {
    let slip = ComWrapper::new(Slip {
        id: id.to_owned(),
        ints: RefCell::default(),
        list: Cell::new(std::ptr::null_mut()),
    });
    let list = slip.to_com_ptr::<IAttributeList>().unwrap();
    slip.list.set(list.as_ptr());
    slip
}

// A host, and whether what it makes is a copy.
struct Context(bool);

impl Class for Context {
    type Interfaces = (IHostApplication,);
}

impl IHostApplicationTrait for Context {
    unsafe fn getName(&self, _name: *mut String128) -> tresult {
        kResultFalse
    }

    unsafe fn createInstance(
        &self,
        cid: *mut TUID,
        _iid: *mut TUID,
        obj: *mut *mut c_void,
    ) -> tresult {
        unsafe { *obj = std::ptr::null_mut() };
        if !self.0 || unsafe { *cid } != COPY {
            return kResultFalse;
        }
        let made = slip(c"").to_com_ptr::<FUnknown>().unwrap();
        unsafe { *obj = made.into_raw().cast() };
        kResultOk
    }
}

// The audio side alone, started by a host of either kind.
fn started(copy: bool) -> ComPtr<IComponent> {
    kit::send::alone();
    let factory = unsafe { ComPtr::from_raw(kit_vst3::factory::<Smooth>()) }.unwrap();
    let [a, b, c, d] = Smooth::INFO.vst3_processor;
    let (cid, mut obj) = (vst3::uid(a, b, c, d), std::ptr::null_mut());
    let iid = IComponent::IID.as_ptr().cast();
    let made = unsafe { factory.createInstance(cid.as_ptr(), iid, &mut obj) };
    assert_eq!(made, kResultOk);
    let component = unsafe { ComPtr::from_raw(obj as *mut IComponent) }.unwrap();
    let host = ComWrapper::new(Context(copy));
    let host = host.to_com_ptr::<FUnknown>().unwrap();
    assert_eq!(unsafe { component.initialize(host.as_ptr()) }, kResultOk);
    component
}

fn uid(of: &ComPtr<IComponent>) -> u64 {
    let asked = slip(WHO);
    let message = asked.to_com_ptr::<IMessage>().unwrap();
    let end = of.cast::<IConnectionPoint>().unwrap();
    assert_eq!(unsafe { end.notify(message.as_ptr()) }, kResultOk);
    let ints = asked.ints.borrow();
    ints[UID] as u64
}

// The others are asked over the links, which no process keeps to
// itself: a plugin made for a test says it is here as any does.
#[test]
fn one_says_which_it_is_and_a_copy_of_it_says_nothing_to_the_others() {
    let spec = kit::Spec::of::<Smooth>();
    let other = std::sync::Arc::new(kit::Shared::new(&spec));
    let _linking = kit::link::start(&other, spec);
    let here = |uid| {
        let peers = other.scope().links.peers();
        peers.iter().any(|peer| peer.uid == uid)
    };
    let (copy, real) = (started(true), started(false));
    let (real_uid, copy_uid) = (uid(&real), uid(&copy));
    assert!(real_uid != 0 && copy_uid != 0 && real_uid != copy_uid);
    let until = Instant::now() + Duration::from_secs(10);
    while !here(real_uid) {
        assert!(Instant::now() < until, "it never said it was here");
        std::thread::sleep(Duration::from_millis(10));
    }
    // Made first, it would have been heard of first.
    std::thread::sleep(Duration::from_millis(300));
    assert!(!here(copy_uid));
}

#[test]
fn a_message_it_does_not_know_is_not_taken() {
    let one = started(false);
    let end = one.cast::<IConnectionPoint>().unwrap();
    let message = slip(c"something.else").to_com_ptr::<IMessage>().unwrap();
    unsafe {
        assert_eq!(end.notify(message.as_ptr()), kResultFalse);
        assert_eq!(end.notify(std::ptr::null_mut()), kResultFalse);
    }
}

// What the format says a stop is for: a tail that was ringing is not
// there when it starts again, and nothing else has it forget.
#[test]
fn one_that_is_stopped_and_started_has_forgotten_what_it_heard() {
    const N: usize = 64;
    let one = started(false);
    let sound = one.cast::<IAudioProcessor>().unwrap();
    let size = SymbolicSampleSizes_::kSample32 as i32;
    let mut setup = ProcessSetup {
        processMode: ProcessModes_::kRealtime as i32,
        symbolicSampleSize: size,
        maxSamplesPerBlock: N as i32,
        sampleRate: 48_000.0,
    };
    let first = |level: f32| {
        let (mut ins, mut outs) = ([[level; N]; 2], [[0.0f32; N]; 2]);
        let mut at = ins.each_mut().map(|ch| ch.as_mut_ptr());
        let mut to = outs.each_mut().map(|ch| ch.as_mut_ptr());
        let bus = |at: &mut [*mut f32; 2]| AudioBusBuffers {
            numChannels: 2,
            silenceFlags: 0,
            __field0: AudioBusBuffers__type0 {
                channelBuffers32: at.as_mut_ptr(),
            },
        };
        let (mut input, mut output) = (bus(&mut at), bus(&mut to));
        let mut data: ProcessData = unsafe { std::mem::zeroed() };
        data.symbolicSampleSize = size;
        data.numSamples = N as i32;
        (data.numInputs, data.numOutputs) = (1, 1);
        (data.inputs, data.outputs) = (&mut input, &mut output);
        assert_eq!(unsafe { sound.process(&mut data) }, kResultOk);
        outs[0][0]
    };
    unsafe {
        assert_eq!(sound.setupProcessing(&mut setup), kResultOk);
        assert_eq!(one.setActive(1), kResultOk);
        assert_eq!(sound.setProcessing(1), kResultOk);
        first(1.0);
        assert!(first(0.0) > 0.4, "it rings on");
        first(1.0);
        assert_eq!(sound.setProcessing(1), kResultOk);
        assert!(first(0.0) > 0.4, "and was not stopped by being told twice");
        first(1.0);
        assert_eq!(sound.setProcessing(0), kResultOk);
        assert_eq!(sound.setProcessing(1), kResultOk);
        assert_eq!(first(0.0), 0.0);
    }
}
