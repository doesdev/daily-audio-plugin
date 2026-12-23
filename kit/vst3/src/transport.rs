//! The host's transport from a VST3 ProcessContext. Each field counts
//! only when the host marks it valid.

use kit::Transport;
use vst3::Steinberg::Vst::IProcessContextRequirements_::Flags_ as Need;
use vst3::Steinberg::Vst::ProcessContext;
use vst3::Steinberg::Vst::ProcessContext_::StatesAndFlags_ as State;

/// What getProcessContextRequirements asks the host for.
pub const NEEDS: u32 = (Need::kNeedProjectTimeMusic
    | Need::kNeedTempo
    | Need::kNeedTransportState
    | Need::kNeedTimeSignature
    | Need::kNeedBarPositionMusic) as u32;

pub fn read(ctx: Option<&ProcessContext>) -> Transport {
    let Some(ctx) = ctx else {
        return Transport::default();
    };

    let has = |flag: u32| ctx.state & flag != 0;
    let playing = has(State::kPlaying as u32);
    Transport {
        playing,
        tempo: has(State::kTempoValid as u32)
            .then_some(ctx.tempo)
            .filter(|t| t.is_finite() && *t > 0.0),
        beats: has(State::kProjectTimeMusicValid as u32)
            .then_some(ctx.projectTimeMusic)
            .filter(|b| b.is_finite()),
        sample: playing.then_some(ctx.projectTimeSamples),
        // The host's numbers are signed; one that is not a count of
        // anything, or a zero, is no grid at all.
        signature: has(State::kTimeSigValid as u32)
            .then(|| {
                u16::try_from(ctx.timeSigNumerator)
                    .ok()
                    .zip(u16::try_from(ctx.timeSigDenominator).ok())
            })
            .flatten()
            .filter(|&(beats, note)| beats > 0 && note > 0),
        bar: has(State::kBarPositionValid as u32)
            .then_some(ctx.barPositionMusic)
            .filter(|b| b.is_finite()),
        recording: has(State::kRecording as u32),
        // Sent apart from the rest, as an event: see `Processor`.
        scale: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(state: u32) -> ProcessContext {
        let mut ctx: ProcessContext = unsafe { std::mem::zeroed() };
        ctx.state = state;
        ctx.projectTimeSamples = 456_000;
        ctx.projectTimeMusic = 19.0;
        ctx.tempo = 120.0;
        ctx.barPositionMusic = 16.0;
        ctx.timeSigNumerator = 3;
        ctx.timeSigDenominator = 4;
        ctx
    }

    #[test]
    fn reads_what_the_host_marks_valid() {
        let all = (State::kTempoValid
            | State::kProjectTimeMusicValid
            | State::kTimeSigValid
            | State::kBarPositionValid) as u32;
        let rolling = Transport {
            playing: true,
            tempo: Some(120.0),
            beats: Some(19.0),
            sample: Some(456_000),
            signature: Some((3, 4)),
            bar: Some(16.0),
            recording: false,
            scale: None,
        };
        let recording = Transport {
            recording: true,
            ..rolling
        };
        let stopped = Transport {
            playing: false,
            sample: None,
            ..rolling
        };
        let cases = [
            (
                "rolling",
                Some(context(all | State::kPlaying as u32)),
                rolling,
            ),
            ("stopped", Some(context(all)), stopped),
            (
                "recording",
                Some(context(all | (State::kPlaying | State::kRecording) as u32)),
                recording,
            ),
            ("nothing valid", Some(context(0)), Transport::default()),
            ("no context", None, Transport::default()),
        ];

        for (name, ctx, want) in cases {
            assert_eq!(read(ctx.as_ref()), want, "{name}");
        }
        // Numbers a host marks valid that are no signature.
        for (beats, note) in [(-3, 4), (4, 0), (0, 4), (70_000, 4)] {
            let mut broken = context(all);
            broken.timeSigNumerator = beats;
            broken.timeSigDenominator = note;
            assert_eq!(read(Some(&broken)).signature, None, "{beats}/{note}");
        }
    }
}
