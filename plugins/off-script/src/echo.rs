//! The echo: a line read a note of the song's tempo behind, with what
//! comes round again losing a little of its top each time. What is
//! sent is the sound as it was a while ago, since the habit answers
//! for a moment only once it has heard past it; it is written into
//! the line as far back as that, so every echo lands a whole note
//! after what it echoes, as if it had been sent at once.

use kit_dsp::Smooth;

/// The longest an echo can be, in seconds: a half note at 40 beats a
/// minute. Longer is held to this.
pub const LONGEST_S: f64 = 3.0;
/// What each choice of Time is, in quarter notes.
pub const NOTES: [f64; 7] = [0.25, 1.0 / 3.0, 0.5, 0.75, 1.0, 1.5, 2.0];
/// How far past Margin a moment goes before the whole of it is sent,
/// in dB.
pub const SPREAD_DB: f32 = 6.0;

// How fast a new length is taken up, in ms: a tempo that moves bends
// the echo rather than breaking it.
const GLIDE_MS: f32 = 60.0;
// How fast Repeats and Tone are followed, in ms.
const EASE_MS: f32 = 20.0;

/// How long the echo is for a choice of Time at a tempo, in samples.
pub fn echo_samples(choice: usize, tempo: f64, rate: f32) -> f64 {
    let note = NOTES[choice.min(NOTES.len() - 1)];
    let tempo = tempo.clamp(10.0, 1_000.0);
    (note * 60.0 / tempo * rate as f64).min(LONGEST_S * rate as f64)
}

/// How loud the `n`th echo is against what was sent, in dB, at a
/// Repeats of `feedback` percent, before Tone.
pub fn repeat_db(feedback: f32, n: usize) -> f32 {
    20.0 * (feedback / 100.0).max(1e-6).log10() * (n as f32 - 1.0)
}

/// How much of the sound is sent, from nought to one, for a moment
/// `stray` dB over its habit.
pub fn sent_share(stray: f32, margin: f32) -> f32 {
    let t = ((stray - margin) / SPREAD_DB).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub struct Echo {
    rate: f32,
    lines: [Vec<f32>; 2],
    write: usize,
    // How much of the line has been written since the last reset: a
    // reset only says so, since clearing seconds of line would take
    // longer than a host's smallest buffer lasts.
    filled: usize,
    // How long ago what is sent was heard, in samples.
    behind: usize,
    length: Smooth,
    wanted: f64,
    feedback: Smooth,
    fed: f32,
    tone: Smooth,
    toned: f32,
    // Each side's top, taken off by one pole: gently, with no ring on
    // a hit's edge. Kept in doubles, as a filter's memory is.
    tops: [f64; 2],
}

impl Echo {
    pub fn new(rate: f32, behind: usize) -> Self {
        let size = (LONGEST_S * rate as f64) as usize + behind + 4;
        let start = rate as f64 * 0.5;
        Self {
            rate,
            lines: [vec![0.0; size], vec![0.0; size]],
            write: 0,
            filled: 0,
            behind,
            length: Smooth::new(start as f32, GLIDE_MS, rate),
            wanted: start,
            feedback: Smooth::new(0.45, EASE_MS, rate),
            fed: 0.45,
            tone: Smooth::new(6_500.0, EASE_MS, rate),
            toned: 6_500.0,
            tops: [0.0; 2],
        }
    }

    pub fn reset(&mut self) {
        self.filled = 0;
        self.tops = [0.0; 2];
    }

    /// Takes a block's settings: the length in samples, how much comes
    /// round, and where the top goes.
    pub fn set(&mut self, length: f64, feedback: f32, tone: f32) {
        // Never sooner than what is sent was heard.
        self.wanted = length.max(self.behind as f64 + 1.0);
        self.fed = feedback;
        self.toned = tone.min(self.rate * 0.45);
    }

    /// One sample of what is sent, as it was heard `behind` ago: gives
    /// the echo now.
    pub fn next(&mut self, sent: [f32; 2]) -> [f32; 2] {
        let size = self.lines[0].len();
        let length = self.length.next(self.wanted as f32) as f64;
        let feedback = self.feedback.next(self.fed);
        let tone = self.tone.next(self.toned);
        // Read `length` behind where this sample is written, between
        // two samples, and nothing from before the line was filled.
        let back = length.clamp(1.0, (size - 2) as f64);
        let whole = back.floor() as usize;
        let part = (back - whole as f64) as f32;
        let filled = self.filled;
        let at = |line: &[f32], ago: usize| match ago <= filled {
            true => line[(self.write + size - ago) % size],
            false => 0.0,
        };
        let pole = (-std::f64::consts::TAU * tone as f64 / self.rate as f64).exp();
        let mut out = [0.0f32; 2];
        for (ch, out) in out.iter_mut().enumerate() {
            let line = &self.lines[ch];
            let read = at(line, whole) * (1.0 - part) + at(line, whole + 1) * part;
            let top = &mut self.tops[ch];
            *top = read as f64 + (*top - read as f64) * pole;
            *out = *top as f32;
        }
        for (ch, line) in self.lines.iter_mut().enumerate() {
            // What comes round, at this sample; what was sent goes in
            // as far back as it was heard, which is not yet read.
            line[self.write] = out[ch] * feedback;
            line[(self.write + size - self.behind) % size] += sent[ch];
        }
        self.write = (self.write + 1) % size;
        self.filled = (self.filled + 1).min(size);
        out
    }
}
