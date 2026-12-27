//! Where the host's song is, for an editor that shows it: its tempo,
//! the bar and the beat, and whether it plays or records.
//!
//! The audio thread notes it at each block, and only once an editor
//! has asked. It never waits to: a block that finds the last being read
//! goes by without, and the next one tells.

use crate::Transport;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct Song {
    wanted: AtomicBool,
    now: Mutex<Option<Now>>,
}

/// Where the song stood at the start of the last block.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Now {
    pub playing: bool,
    pub recording: bool,
    pub looping: bool,
    pub tempo: Option<f64>,
    /// Quarter notes from the project's start, and where this bar began.
    pub beats: Option<f64>,
    pub bar: Option<f64>,
    /// How many bars came before this one (`Transport::bars`).
    pub bars: Option<i32>,
    pub signature: Option<(u16, u16)>,
}

impl From<&Transport> for Now {
    fn from(host: &Transport) -> Self {
        let real = |v: Option<f64>| v.filter(|v| v.is_finite());
        Self {
            playing: host.playing,
            recording: host.recording,
            looping: host.looping,
            tempo: real(host.tempo).filter(|tempo| *tempo > 0.0),
            beats: real(host.beats),
            bar: real(host.bar_start()),
            bars: host.bars(),
            signature: host.signature.filter(|(top, under)| *top > 0 && *under > 0),
        }
    }
}

impl Song {
    /// Whether an editor shows it.
    pub fn watch(&self, on: bool) {
        self.wanted.store(on, Ordering::Relaxed);
    }

    /// From the audio thread, at the start of a block.
    pub fn note(&self, host: &Transport) {
        if !self.wanted.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut now) = self.now.try_lock() {
            *now = Some(host.into());
        }
    }

    /// Where it was at the last block noted, if any was.
    pub fn now(&self) -> Option<Now> {
        *self.now.lock().ok()?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_the_song_is_is_noted_only_once_it_is_asked_for() {
        let song = Song::default();
        let host = Transport {
            playing: true,
            tempo: Some(96.5),
            beats: Some(13.5),
            signature: Some((3, 4)),
            ..Transport::default()
        };
        song.note(&host);
        assert_eq!(song.now(), None);
        song.watch(true);
        song.note(&host);
        let now = song.now().unwrap();
        assert_eq!((now.playing, now.tempo), (true, Some(96.5)));
        // The fifth bar of three, a beat and a half in.
        assert_eq!((now.bars, now.bar), (Some(4), Some(12.0)));
    }

    #[test]
    fn what_a_host_says_that_is_no_number_is_not_told() {
        let song = Song::default();
        song.watch(true);
        song.note(&Transport {
            tempo: Some(f64::NAN),
            beats: Some(f64::INFINITY),
            signature: Some((4, 0)),
            ..Transport::default()
        });
        assert_eq!(song.now(), Some(Now::default()));
    }

    #[test]
    fn a_block_goes_on_without_when_it_is_being_read() {
        let song = Song::default();
        song.watch(true);
        let held = song.now.lock().unwrap();
        song.note(&Transport::default());
        assert!(held.is_none());
    }
}
