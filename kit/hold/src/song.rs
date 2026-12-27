//! Where the song is, as whoever holds a plugin tells it: each format
//! is told what it has a word for.

/// Where the song stands at the first sample of a block.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Song {
    pub playing: bool,
    pub recording: bool,
    /// Quarter notes a minute.
    pub tempo: Option<f64>,
    /// Quarter notes from the song's start.
    pub beats: Option<f64>,
    /// Samples from the song's start.
    pub sample: Option<i64>,
    /// Beats in a bar over the note that is one beat, as 6/8.
    pub signature: Option<(u16, u16)>,
    /// Where the bar began, in quarter notes from the song's start.
    pub bar: Option<f64>,
    /// How many bars came before it: a VST3 has no word for it.
    pub bars: Option<i32>,
    pub looping: bool,
    /// Where the loop starts and ends, in quarter notes.
    pub cycle: Option<(f64, f64)>,
    /// How many pictures a second, and whether that is a thousandth
    /// part slower, and whether numbers are left out: a CLAP has no
    /// word for it, nor for the clock.
    pub frames: Option<(u32, bool, bool)>,
    /// The machine's clock, in nanoseconds.
    pub clock: Option<i64>,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use kit::Transport;

    pub fn rolling() -> Song {
        Song {
            playing: true,
            recording: true,
            tempo: Some(127.3),
            beats: Some(1234.5678),
            sample: Some(7_654_321),
            signature: Some((7, 8)),
            bar: Some(1232.0),
            bars: Some(352),
            looping: true,
            cycle: Some((1200.5, 1300.25)),
            frames: None,
            clock: None,
        }
    }

    pub fn near(a: Option<f64>, b: Option<f64>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-8,
            (a, b) => a == b,
        }
    }

    /// Whether what one of ours read is what was told, of all that both
    /// formats have a word for.
    #[track_caller]
    pub fn same(read: &Transport, told: &Song, what: &str) {
        let flags = |a, b, c| [a, b, c];
        assert_eq!(
            flags(read.playing, read.recording, read.looping),
            flags(told.playing, told.recording, told.looping),
            "{what}"
        );
        assert_eq!(read.tempo, told.tempo, "{what}");
        assert_eq!(read.sample, told.sample, "{what}");
        assert_eq!(read.signature, told.signature, "{what}");
        assert!(near(read.bar, told.bar), "{what}: {:?}", read.bar);
        assert_eq!(read.cycle, told.cycle, "{what}");
    }
}
