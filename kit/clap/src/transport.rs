//! The host's transport from a CLAP process call, as it stands at the
//! block's first sample. Each field counts only when its flag says the
//! host has it.

use clap_sys::events::*;
use clap_sys::fixedpoint::{CLAP_BEATTIME_FACTOR, CLAP_SECTIME_FACTOR};
use kit::Transport;

pub fn read(t: Option<&clap_event_transport>, rate: f32) -> Transport {
    let Some(t) = t else {
        return Transport::default();
    };

    let has = |flag: u32| t.flags & flag != 0;
    let playing = has(CLAP_TRANSPORT_IS_PLAYING);
    let seconds = t.song_pos_seconds as f64 / CLAP_SECTIME_FACTOR as f64;
    Transport {
        playing,
        tempo: has(CLAP_TRANSPORT_HAS_TEMPO)
            .then_some(t.tempo)
            .filter(|t| t.is_finite() && *t > 0.0),
        beats: has(CLAP_TRANSPORT_HAS_BEATS_TIMELINE)
            .then_some(t.song_pos_beats as f64 / CLAP_BEATTIME_FACTOR as f64),
        sample: (playing && has(CLAP_TRANSPORT_HAS_SECONDS_TIMELINE))
            .then(|| (seconds * rate as f64).round() as i64),
        // A signature with a zero in it is no grid at all.
        signature: has(CLAP_TRANSPORT_HAS_TIME_SIGNATURE)
            .then_some((t.tsig_num, t.tsig_denom))
            .filter(|&(beats, note)| beats > 0 && note > 0),
        // The bar's start comes with the beats or not at all.
        bar: has(CLAP_TRANSPORT_HAS_BEATS_TIMELINE)
            .then_some(t.bar_start as f64 / CLAP_BEATTIME_FACTOR as f64),
        bar_number: has(CLAP_TRANSPORT_HAS_BEATS_TIMELINE).then_some(t.bar_number),
        looping: has(CLAP_TRANSPORT_IS_LOOP_ACTIVE),
        // No flag says there is one: a host with none leaves nothing
        // between its ends.
        cycle: has(CLAP_TRANSPORT_HAS_BEATS_TIMELINE)
            .then(|| {
                [t.loop_start_beats, t.loop_end_beats]
                    .map(|at| at as f64 / CLAP_BEATTIME_FACTOR as f64)
            })
            .filter(|[start, end]| end > start)
            .map(Into::into),
        recording: has(CLAP_TRANSPORT_IS_RECORDING),
        // CLAP has no word for any of these.
        scale: None,
        frames: None,
        clock: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transport(flags: u32) -> clap_event_transport {
        let mut t: clap_event_transport = unsafe { std::mem::zeroed() };
        t.flags = flags;
        t.tempo = 90.0;
        t.song_pos_beats = (13.5 * CLAP_BEATTIME_FACTOR as f64) as i64;
        t.song_pos_seconds = 9 * CLAP_SECTIME_FACTOR;
        t.bar_start = 12 * CLAP_BEATTIME_FACTOR;
        t.bar_number = 4;
        t.loop_start_beats = 9 * CLAP_BEATTIME_FACTOR;
        t.loop_end_beats = 21 * CLAP_BEATTIME_FACTOR;
        t.tsig_num = 6;
        t.tsig_denom = 8;
        t
    }

    #[test]
    fn reads_what_the_host_says_it_has() {
        let all = CLAP_TRANSPORT_HAS_TEMPO
            | CLAP_TRANSPORT_HAS_BEATS_TIMELINE
            | CLAP_TRANSPORT_HAS_SECONDS_TIMELINE
            | CLAP_TRANSPORT_HAS_TIME_SIGNATURE;
        let rolling = Transport {
            playing: true,
            tempo: Some(90.0),
            beats: Some(13.5),
            sample: Some(432_000),
            signature: Some((6, 8)),
            bar: Some(12.0),
            bar_number: Some(4),
            looping: false,
            cycle: Some((9.0, 21.0)),
            recording: false,
            scale: None,
            frames: None,
            clock: None,
        };
        let recording = Transport {
            recording: true,
            ..rolling
        };
        let looping = Transport {
            looping: true,
            ..rolling
        };
        // A host with a tempo and nothing of where the song is.
        let tempo_only = Transport {
            playing: true,
            tempo: Some(90.0),
            ..Transport::default()
        };
        let stopped = Transport {
            playing: false,
            sample: None,
            ..rolling
        };
        let cases = [
            (
                "rolling",
                Some(transport(all | CLAP_TRANSPORT_IS_PLAYING)),
                rolling,
            ),
            ("stopped", Some(transport(all)), stopped),
            (
                "recording",
                Some(transport(
                    all | CLAP_TRANSPORT_IS_PLAYING | CLAP_TRANSPORT_IS_RECORDING,
                )),
                recording,
            ),
            (
                "looping",
                Some(transport(
                    all | CLAP_TRANSPORT_IS_PLAYING | CLAP_TRANSPORT_IS_LOOP_ACTIVE,
                )),
                looping,
            ),
            (
                "a tempo alone",
                Some(transport(
                    CLAP_TRANSPORT_HAS_TEMPO | CLAP_TRANSPORT_IS_PLAYING,
                )),
                tempo_only,
            ),
            ("nothing", Some(transport(0)), Transport::default()),
            ("no transport", None, Transport::default()),
        ];

        for (name, t, want) in cases {
            assert_eq!(read(t.as_ref(), 48_000.0), want, "{name}");
        }
        // A signature a host marks as there with a zero in it.
        let mut broken = transport(all);
        broken.tsig_denom = 0;
        assert_eq!(read(Some(&broken), 48_000.0).signature, None);
        // A loop with nothing in it, which is what a host without one
        // leaves there.
        let mut empty = transport(all);
        empty.loop_end_beats = empty.loop_start_beats;
        assert_eq!(read(Some(&empty), 48_000.0).cycle, None);
    }
}
