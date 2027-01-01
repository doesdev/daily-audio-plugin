//! Where the song is, in a VST3's words.

use crate::Song;
use ::vst3::Steinberg::Vst::FrameRate_::FrameRateFlags_ as Rate;
use ::vst3::Steinberg::Vst::ProcessContext;
use ::vst3::Steinberg::Vst::ProcessContext_::StatesAndFlags_ as State;

// The format counts pictures in eightieths.
const PARTS: f64 = 80.0;

/// `ran` is how many samples it has been played in all, whatever the
/// song did meanwhile. `always` is for one that is not ours: there are
/// synths that divide by the tempo without asking whether there is one, and
/// take the host down with them. Ours go by something else where nobody
/// knows it, and are told that nobody does.
pub fn write(song: &Song, rate: f64, ran: i64, always: bool) -> ProcessContext {
    let mut told: ProcessContext = unsafe { std::mem::zeroed() };
    let mut state = State::kContTimeValid as u32;
    let mut has = |flag: bool, of: u32| state |= if flag { of } else { 0 };
    told.sampleRate = rate;
    told.continousTimeSamples = ran;
    told.projectTimeSamples = song.sample.unwrap_or(0);
    told.tempo = song.tempo.unwrap_or(120.0);
    told.projectTimeMusic = song.beats.unwrap_or(0.0);
    told.barPositionMusic = song.bar.unwrap_or(0.0);
    (told.cycleStartMusic, told.cycleEndMusic) = song.cycle.unwrap_or((0.0, 0.0));
    let (beats, note) = song.signature.unwrap_or((4, 4));
    (told.timeSigNumerator, told.timeSigDenominator) = (beats.into(), note.into());
    told.systemTime = song.clock.unwrap_or(0);
    if let Some((a_second, pulled_down, drops)) = song.frames {
        let flag = |on: bool, of: u32| if on { of } else { 0 };
        told.frameRate.framesPerSecond = a_second;
        told.frameRate.flags =
            flag(pulled_down, Rate::kPullDownRate as u32) | flag(drops, Rate::kDropRate as u32);
        // Which picture this is has to come with how many there are a
        // second. It is counted from the song's start, which is all
        // that is known of it here.
        let slow = if pulled_down { 1000.0 / 1001.0 } else { 1.0 };
        let seconds = song.sample.unwrap_or(0) as f64 / rate;
        told.smpteOffsetSubframes = (seconds * a_second as f64 * slow * PARTS) as i32;
    }
    has(song.playing, State::kPlaying as u32);
    has(song.recording, State::kRecording as u32);
    has(song.looping, State::kCycleActive as u32);
    has(always || song.tempo.is_some(), State::kTempoValid as u32);
    has(song.beats.is_some(), State::kProjectTimeMusicValid as u32);
    has(song.signature.is_some(), State::kTimeSigValid as u32);
    has(song.bar.is_some(), State::kBarPositionValid as u32);
    has(song.cycle.is_some(), State::kCycleValid as u32);
    has(song.frames.is_some(), State::kSmpteValid as u32);
    has(song.clock.is_some(), State::kSystemTimeValid as u32);
    told.state = state;
    told
}
