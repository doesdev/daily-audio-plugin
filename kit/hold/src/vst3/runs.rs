//! The half of a held VST3 that plays.

use super::changes::{Going, Object, Played, Point, Said, Told};
use super::held::Made;
use super::song;
use super::values::Values;
use crate::Song;
use crate::runs::{MOST, Moved, Note, Notes, Plays, Ports, Shape, What};
use ::vst3::Steinberg::Vst::ControllerNumbers_::{kAfterTouch, kCountCtrlNumber, kPitchBend};
use ::vst3::Steinberg::Vst::*;
use ::vst3::Steinberg::*;
use std::sync::Arc;
use std::sync::atomic::Ordering;

const KINDS: usize = kCountCtrlNumber as usize;
/// Which setting stands in for each controller on each channel: the
/// format gives a plugin no controllers.
pub type StandIns = Box<[Option<u32>]>;

pub fn stand_ins(ask: impl Fn(i16, i16) -> Option<u32>) -> StandIns {
    let all = (0..16).flat_map(|channel| (0..KINDS as i16).map(move |kind| (channel, kind)));
    all.map(|(channel, kind)| ask(channel, kind)).collect()
}

pub struct Runs {
    made: Arc<Made>,
    values: Arc<Values>,
    stand_ins: StandIns,
    ins: Vec<AudioBusBuffers>,
    outs: Vec<AudioBusBuffers>,
    told: Object<Told, IParameterChanges>,
    said: Object<Said, IParameterChanges>,
    going_in: Object<Going, IEventList>,
    played: Object<Played, IEventList>,
    notes: Notes,
    moved: Vec<Moved>,
    // Whether it has been told that blocks are coming.
    going: bool,
    // Whether it is one of ours, which can be told that the tempo is not
    // known and does forget when it is told to.
    ours: bool,
    // How late it is, and how much of what comes next is from before it was
    // to forget.
    late: usize,
    old: usize,
    offline: bool,
    frames: i64,
    rate: f64,
}

fn blank(channels: &[usize]) -> Vec<AudioBusBuffers> {
    let bus = |n: &usize| AudioBusBuffers {
        numChannels: *n as i32,
        silenceFlags: 0,
        __field0: AudioBusBuffers__type0 {
            channelBuffers32: std::ptr::null_mut(),
        },
    };
    channels.iter().map(bus).collect()
}

fn point(raw: &mut [AudioBusBuffers], ports: &mut Ports) -> *mut AudioBusBuffers {
    ports.point();
    for (raw, at) in raw.iter_mut().zip(&mut ports.at) {
        raw.__field0.channelBuffers32 = at.as_mut_ptr();
        raw.silenceFlags = 0;
    }
    match raw.is_empty() {
        true => std::ptr::null_mut(),
        false => raw.as_mut_ptr(),
    }
}

impl Runs {
    pub fn new(
        made: Arc<Made>,
        values: Arc<Values>,
        stand_ins: StandIns,
        shape: &Shape,
        rate: f64,
        ours: bool,
    ) -> Self {
        let late = unsafe { made.sound.getLatencySamples() } as usize;
        // Every setting could be said to have moved at once.
        let most = values.len().clamp(64, MOST);
        Self {
            offline: made.offline.load(Ordering::Relaxed),
            made,
            values,
            stand_ins,
            ins: blank(&shape.ins),
            outs: blank(&shape.outs),
            told: Told::new(MOST),
            said: Said::new(most),
            going_in: Going::new(MOST),
            played: Played::new(),
            notes: Notes::new(),
            moved: Vec::with_capacity(2 * MOST),
            going: false,
            ours,
            late,
            old: 0,
            frames: 0,
            rate,
        }
    }

    // What was moved in its editor since the last block: told to this
    // half, which nobody else will tell, and to whoever holds it.
    fn hear_edits(&mut self) {
        let Ok(mut edits) = self.made.context.edits.try_lock() else {
            return;
        };
        let take = edits.len().min(self.told.room());
        for edit in edits.drain(..take) {
            if let What::To(value) = edit.moved.what {
                let id = edit.moved.id;
                self.told.tell(Point { id, at: 0, value });
            }
            if !edit.told {
                self.moved.push(edit.moved);
            }
        }
    }
}

impl Plays for Runs {
    fn set(&mut self, id: u32, value: f64, at: u32) -> bool {
        let at = i32::try_from(at).unwrap_or(i32::MAX);
        let value = value.clamp(0.0, 1.0);
        let told = self.told.tell(Point { id, at, value });
        if told {
            self.values.put(id, value);
        }
        told
    }

    fn midi(&mut self, data: [u8; 3], at: u32) -> bool {
        let [status, a, b] = data;
        let at = i32::try_from(at).unwrap_or(i32::MAX);
        let channel = i16::from(status & 0x0F);
        let (pitch, level) = (i16::from(a), f32::from(b) / 127.0);
        let on = NoteOnEvent {
            channel,
            pitch,
            tuning: 0.0,
            velocity: level,
            length: 0,
            noteId: -1,
        };
        let off = NoteOffEvent {
            channel,
            pitch,
            velocity: level,
            noteId: -1,
            tuning: 0.0,
        };
        let pressure = PolyPressureEvent {
            channel,
            pitch,
            pressure: level,
            noteId: -1,
        };
        use Event_::EventTypes_::*;
        let (kind, body) = match status & 0xF0 {
            0x90 if b > 0 => (kNoteOnEvent, Event__type0 { noteOn: on }),
            0x80 | 0x90 => (kNoteOffEvent, Event__type0 { noteOff: off }),
            0xA0 => (
                kPolyPressureEvent,
                Event__type0 {
                    polyPressure: pressure,
                },
            ),
            kind => {
                let (kind, value) = match kind {
                    0xB0 => (usize::from(a), f64::from(b) / 127.0),
                    0xD0 => (kAfterTouch as usize, f64::from(a) / 127.0),
                    0xE0 => {
                        let bend = u16::from(b & 0x7F) << 7 | u16::from(a & 0x7F);
                        (kPitchBend as usize, f64::from(bend) / 16383.0)
                    }
                    _ => return false,
                };
                let row = channel as usize * KINDS + kind;
                let id = self.stand_ins.get(row).copied().flatten();
                return id.is_some_and(|id| self.told.tell(Point { id, at, value }));
            }
        };
        self.going_in.tell(Event {
            busIndex: 0,
            sampleOffset: at,
            ppqPosition: 0.0,
            flags: Event_::EventFlags_::kIsLive as u16,
            r#type: kind as u16,
            __field0: body,
        })
    }

    fn moved(&self) -> &[Moved] {
        &self.moved
    }

    fn notes(&self) -> &[Note] {
        self.notes.all()
    }

    fn block(
        &mut self,
        frames: usize,
        ins: &mut Ports,
        outs: &mut Ports,
        song: Option<&Song>,
    ) -> bool {
        self.moved.clear();
        self.hear_edits();
        if !self.going {
            // Many have nothing to do for this and say so.
            unsafe { self.made.sound.setProcessing(1) };
            self.going = true;
        }
        self.told.deal(frames);
        self.going_in.within(frames);
        self.said.clear();
        let song = song.copied().unwrap_or_default();
        let mut song = song::write(&song, self.rate, self.frames, !self.ours);
        let mode = match self.offline {
            true => ProcessModes_::kOffline,
            false => ProcessModes_::kRealtime,
        };
        let mut data = ProcessData {
            processMode: mode as i32,
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            numSamples: frames as i32,
            numInputs: self.ins.len() as i32,
            numOutputs: self.outs.len() as i32,
            inputs: point(&mut self.ins, ins),
            outputs: point(&mut self.outs, outs),
            inputParameterChanges: self.told.as_ptr(),
            outputParameterChanges: self.said.as_ptr(),
            inputEvents: self.going_in.as_ptr(),
            outputEvents: self.played.as_ptr(),
            processContext: &mut song,
        };
        let done = unsafe { self.made.sound.process(&mut data) };
        self.told.clear();
        self.going_in.clear();
        self.played.take(frames, &mut self.notes);
        self.frames += frames as i64;
        for (id, value) in self.said.all() {
            let value = value.clamp(0.0, 1.0);
            if self.values.put(id, value) && self.moved.len() < self.moved.capacity() {
                self.moved.push(Moved {
                    id,
                    what: What::To(value),
                });
            }
        }
        let old = self.old.min(frames);
        self.old -= old;
        let sounds = outs.sound.iter_mut().flatten();
        sounds.for_each(|sound| sound[..old].fill(0.0));
        done == kResultOk
    }

    fn reset(&mut self) {
        if self.going {
            unsafe {
                self.made.sound.setProcessing(0);
                self.made.sound.setProcessing(1);
            }
            // That clears one that was made to, and some were not: they go
            // on with what they held back. One that forgot has nothing to
            // say for as long but what rings ahead of a sudden start.
            self.old = if self.ours { 0 } else { self.late };
        }
    }
}

impl Drop for Runs {
    fn drop(&mut self) {
        if self.going {
            unsafe { self.made.sound.setProcessing(0) };
        }
    }
}
