//! MIDI 1.0 bytes as VST3 events. Notes become note events; CC and pitch
//! bend become legacy MIDI CC out events, VST3's only way to send bend.
//! A keyboard's notes come back the other way; VST3 hands controllers
//! in as parameters, not events, so only notes come in here.

use kit::{Event as Midi, Scale};
use vst3::Steinberg::Vst::{
    ControllerNumbers_, Event, Event_, Event__type0, LegacyMIDICCOutEvent, NoteOffEvent,
    NoteOnEvent, PolyPressureEvent,
};

// The host assigns note ids; -1 says this event has none of its own.
const NO_NOTE_ID: i32 = -1;

pub fn to_event(midi: Midi) -> Option<Event> {
    let [status, a, b] = midi.data;
    let channel = (status & 0x0F) as i16;

    let (kind, body) = match status & 0xF0 {
        0x90 => (
            Event_::EventTypes_::kNoteOnEvent,
            Event__type0 {
                noteOn: NoteOnEvent {
                    channel,
                    pitch: a as i16,
                    tuning: 0.0,
                    velocity: b as f32 / 127.0,
                    length: 0,
                    noteId: NO_NOTE_ID,
                },
            },
        ),
        0x80 => (
            Event_::EventTypes_::kNoteOffEvent,
            Event__type0 {
                noteOff: NoteOffEvent {
                    channel,
                    pitch: a as i16,
                    velocity: b as f32 / 127.0,
                    noteId: NO_NOTE_ID,
                    tuning: 0.0,
                },
            },
        ),
        0xA0 => (
            Event_::EventTypes_::kPolyPressureEvent,
            Event__type0 {
                polyPressure: PolyPressureEvent {
                    channel,
                    pitch: a as i16,
                    pressure: b as f32 / 127.0,
                    noteId: NO_NOTE_ID,
                },
            },
        ),
        0xB0 => cc_out(a, channel, b, 0),
        0xD0 => cc_out(ControllerNumbers_::kAfterTouch as u8, channel, a, 0),
        0xE0 => cc_out(ControllerNumbers_::kPitchBend as u8, channel, a, b),
        _ => return None,
    };

    Some(Event {
        busIndex: 0,
        sampleOffset: midi.offset as i32,
        ppqPosition: 0.0,
        flags: Event_::EventFlags_::kIsLive as u16,
        r#type: kind as u16,
        __field0: body,
    })
}

/// A note event from the host's MIDI in as MIDI 1.0 bytes at its
/// sample offset; `None` for anything else.
pub fn from_event(ev: &Event) -> Option<Midi> {
    let offset = ev.sampleOffset.max(0) as u32;
    let seven = |v: f32| (v.clamp(0.0, 1.0) * 127.0).round() as u8;
    let data = unsafe {
        match ev.r#type as Event_::EventTypes {
            Event_::EventTypes_::kNoteOnEvent => {
                let n = ev.__field0.noteOn;
                // A velocity of 0 would read as an end.
                [
                    0x90 | (n.channel & 0x0F) as u8,
                    n.pitch.clamp(0, 127) as u8,
                    seven(n.velocity).max(1),
                ]
            }
            Event_::EventTypes_::kNoteOffEvent => {
                let n = ev.__field0.noteOff;
                [
                    0x80 | (n.channel & 0x0F) as u8,
                    n.pitch.clamp(0, 127) as u8,
                    seven(n.velocity),
                ]
            }
            Event_::EventTypes_::kPolyPressureEvent => {
                let n = ev.__field0.polyPressure;
                [
                    0xA0 | (n.channel & 0x0F) as u8,
                    n.pitch.clamp(0, 127) as u8,
                    seven(n.pressure),
                ]
            }
            _ => return None,
        }
    };
    Some(Midi { offset, data })
}

/// A scale from the host, a chord track's say; `None` for anything else,
/// and for one with no notes, which is no scale. The root comes as a
/// note or a pitch class.
pub fn scale_of(ev: &Event) -> Option<Scale> {
    if ev.r#type as Event_::EventTypes != Event_::EventTypes_::kScaleEvent {
        return None;
    }
    let sent = unsafe { ev.__field0.scale };
    let steps = sent.mask as u16 & 0xFFF;
    (steps != 0).then(|| Scale {
        root: sent.root.rem_euclid(12) as u8,
        steps: steps | 1,
    })
}

fn cc_out(control: u8, channel: i16, value: u8, value2: u8) -> (Event_::EventTypes, Event__type0) {
    (
        Event_::EventTypes_::kLegacyMIDICCOutEvent,
        Event__type0 {
            midiCCOut: LegacyMIDICCOutEvent {
                controlNumber: control,
                channel: channel as i8,
                value: value as i8,
                value2: value2 as i8,
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_round_trip() {
        let cases = [
            ([0x90, 60, 100], Some([0x90, 60, 100])),
            ([0x93, 72, 1], Some([0x93, 72, 1])),
            ([0x80, 60, 0], Some([0x80, 60, 0])),
            // How fast it was let go.
            ([0x8F, 60, 77], Some([0x8F, 60, 77])),
            // Pressure on one key.
            ([0xA0, 61, 0], Some([0xA0, 61, 0])),
            ([0xA9, 127, 127], Some([0xA9, 127, 127])),
            // A controller goes out, but does not come back as a note.
            ([0xB0, 1, 64], None),
            ([0xE0, 0, 64], None),
        ];

        for (data, want) in cases {
            let ev = to_event(Midi { offset: 7, data }).expect("an event");
            assert_eq!(ev.sampleOffset, 7);
            let back = from_event(&ev);
            assert_eq!(back.map(|m| m.data), want, "{data:?}");
            assert!(back.is_none_or(|m| m.offset == 7));
        }
        // As the format has them, and not only as they come back.
        let raw = |data| to_event(Midi { offset: 0, data }).unwrap();
        let off = unsafe { raw([0x82, 64, 127]).__field0.noteOff };
        assert_eq!((off.channel, off.pitch, off.velocity), (2, 64, 1.0));
        let on_key = unsafe { raw([0xA2, 64, 127]).__field0.polyPressure };
        let said = (on_key.channel, on_key.pitch, on_key.pressure);
        assert_eq!(said, (2, 64, 1.0));

        let none = to_event(Midi {
            offset: 0,
            data: [0xF8, 0, 0],
        });
        assert!(none.is_none(), "a clock tick is not sent");
    }
}
