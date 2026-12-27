//! Where the song is, in a CLAP's words.

use crate::Song;
use clap_sys::events::*;
use clap_sys::fixedpoint::{CLAP_BEATTIME_FACTOR, CLAP_SECTIME_FACTOR};

pub fn write(at: &Song, rate: f64) -> clap_event_transport {
    let mut t: clap_event_transport = unsafe { std::mem::zeroed() };
    t.header = clap_event_header {
        size: size_of::<clap_event_transport>() as u32,
        time: 0,
        space_id: CLAP_CORE_EVENT_SPACE_ID,
        type_: CLAP_EVENT_TRANSPORT,
        flags: 0,
    };
    let beats = |x: f64| (x * CLAP_BEATTIME_FACTOR as f64).round() as i64;
    let mut say = |has: bool, flag: u32| {
        if has {
            t.flags |= flag;
        }
    };
    say(at.playing, CLAP_TRANSPORT_IS_PLAYING);
    say(at.recording, CLAP_TRANSPORT_IS_RECORDING);
    say(at.looping, CLAP_TRANSPORT_IS_LOOP_ACTIVE);
    say(at.tempo.is_some(), CLAP_TRANSPORT_HAS_TEMPO);
    say(at.beats.is_some(), CLAP_TRANSPORT_HAS_BEATS_TIMELINE);
    say(at.sample.is_some(), CLAP_TRANSPORT_HAS_SECONDS_TIMELINE);
    say(at.signature.is_some(), CLAP_TRANSPORT_HAS_TIME_SIGNATURE);
    t.tempo = at.tempo.unwrap_or(0.0);
    t.song_pos_beats = beats(at.beats.unwrap_or(0.0));
    // CLAP has no way to say that these two are not known.
    t.bar_start = beats(at.bar.unwrap_or(0.0));
    t.bar_number = at.bars.unwrap_or(0);
    let time = |x: f64| (x * CLAP_SECTIME_FACTOR as f64).round() as i64;
    t.song_pos_seconds = time(at.sample.unwrap_or(0) as f64 / rate);
    if let Some((start, end)) = at.cycle {
        (t.loop_start_beats, t.loop_end_beats) = (beats(start), beats(end));
        // By the tempo as it is now, which is all there is to go by.
        if let Some(tempo) = at.tempo {
            t.loop_start_seconds = time(start * 60.0 / tempo);
            t.loop_end_seconds = time(end * 60.0 / tempo);
        }
    }
    (t.tsig_num, t.tsig_denom) = at.signature.unwrap_or((0, 0));
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::tests::{near, rolling, same};
    use kit_clap::transport::read;

    #[test]
    fn what_a_clap_is_told_of_the_song_is_read_as_it_was() {
        let stopped = Song {
            playing: false,
            sample: None,
            looping: false,
            recording: false,
            ..rolling()
        };
        for (what, song) in [
            ("rolling", rolling()),
            ("stopped", stopped),
            ("nothing", Song::default()),
        ] {
            for rate in [44_100.0, 48_000.0, 192_000.0] {
                let back = read(Some(&write(&song, rate)), rate as f32);
                same(&back, &song, &format!("{what} at {rate}"));
                assert_eq!(back.bar_number, song.bars, "{what}");
                assert!(near(back.beats, song.beats), "{what}");
            }
        }
    }

    #[test]
    fn a_loop_is_told_in_seconds_too_where_there_is_a_tempo() {
        let song = Song {
            tempo: Some(120.0),
            cycle: Some((8.0, 16.0)),
            ..Song::default()
        };
        let told = write(&song, 48_000.0);
        assert_eq!(told.loop_start_seconds, 4 * CLAP_SECTIME_FACTOR);
        assert_eq!(told.loop_end_seconds, 8 * CLAP_SECTIME_FACTOR);
    }
}
