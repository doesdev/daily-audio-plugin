//! The loop: a line the sound goes round, read a row ago, each place
//! from the place the method says its sound was in then. Because the
//! reading is inside the loop, every time round is one change on from
//! the time before, and what is played now joins the row as it is.

use crate::ring::{MOST_BELLS, came_from, change, course};
use kit::Transport;
use kit_dsp::Smooth;

/// The longest row, in seconds: a longer one is rung at strokes of
/// half the length, as many times over as it takes.
pub const LONGEST_ROW_S: f64 = 6.0;
/// What each choice of Stroke is, in quarter notes; the first is none.
pub const NOTES: [f64; 8] = [0.0, 0.125, 0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0, 2.0];

// What the line must hold: the longest row, a stroke over for a place
// read from the one after it, and the longest edge.
const LINE_S: f64 = LONGEST_ROW_S * 1.25 + 0.1;
// How fast Fall and Freeze are followed, in ms.
const EASE_MS: f32 = 20.0;

/// What a block's settings ask of the loop.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub method: usize,
    pub bells: usize,
    pub note: usize,
    pub stroke_ms: f64,
    pub fall: f32,
    pub frozen: bool,
    pub edge_ms: f64,
}

/// One stroke in quarter notes, or with none chosen or no tempo told
/// None, and the stroke set by hand is used.
pub fn stroke_of(note: usize, tempo: Option<f64>) -> Option<f64> {
    let note = NOTES[note.min(NOTES.len() - 1)];
    match tempo {
        Some(bpm) if note > 0.0 && bpm.is_finite() && bpm > 0.0 => Some(note),
        _ => None,
    }
}

pub struct Echo {
    rate: f64,
    lines: [Vec<f32>; 2],
    write: usize,
    // How much of the line has been written since the last reset: a
    // reset only says so, since clearing seconds of line would take
    // longer than a host's smallest buffer lasts.
    filled: usize,
    // Where the ringing is, in rows, and how far it goes a sample.
    phase: f64,
    step: f64,
    // The row and the stroke, in samples.
    row: f64,
    stroke: f64,
    // What the block asked.
    ring: Ring,
    // The delay being read now, the one it is leaving, and how far
    // through leaving it is, 0 to 1.
    now: f64,
    was: f64,
    left: f64,
    edge: f64,
    // What goes round is eased, and so is what comes in.
    gain: Smooth,
    taken: Smooth,
    // Where the last sample stood, for the page.
    at: (usize, usize),
}

impl Echo {
    pub fn new(rate: f32) -> Self {
        let length = (LINE_S * rate as f64) as usize + 4;
        let ring = Ring {
            method: 0,
            bells: MOST_BELLS,
            note: 0,
            stroke_ms: 250.0,
            fall: 0.8,
            frozen: false,
            edge_ms: 5.0,
        };
        let stroke = 0.25 * rate as f64;
        Self {
            rate: rate as f64,
            lines: [vec![0.0; length], vec![0.0; length]],
            write: 0,
            filled: 0,
            phase: 0.0,
            step: 1.0 / (stroke * MOST_BELLS as f64),
            row: stroke * MOST_BELLS as f64,
            stroke,
            ring,
            now: stroke * MOST_BELLS as f64,
            was: stroke * MOST_BELLS as f64,
            left: 1.0,
            edge: 1.0,
            gain: Smooth::new(0.8, EASE_MS, rate),
            taken: Smooth::new(1.0, EASE_MS, rate),
            at: (0, 0),
        }
    }

    pub fn reset(&mut self) {
        self.filled = 0;
        self.phase = 0.0;
        self.left = 1.0;
    }

    /// Takes a block's settings and where the host stands.
    pub fn begin(&mut self, ring: &Ring, transport: &Transport) {
        self.ring = *ring;
        let bells = ring.bells as f64;
        let synced = stroke_of(ring.note, transport.tempo);
        let mut stroke = match (synced, transport.tempo) {
            (Some(note), Some(bpm)) => note * 60.0 / bpm * self.rate,
            _ => ring.stroke_ms / 1000.0 * self.rate,
        }
        .max(1.0);
        // A row too long for the line is rung at half the stroke, so
        // it stays in time with the song.
        let mut halved = 1.0;
        while stroke * bells > LONGEST_ROW_S * self.rate {
            stroke *= 0.5;
            halved *= 0.5;
        }
        self.stroke = stroke;
        self.row = stroke * bells;
        self.step = 1.0 / self.row;
        self.edge = (ring.edge_ms / 1000.0 * self.rate).max(1.0);
        // Playing in time with the song, the rows are counted from its
        // start, so a bar rings the same row however it is reached.
        if let (Some(note), Some(beats), true) = (synced, transport.beats, transport.playing)
            && beats.is_finite()
        {
            self.phase = beats / (note * halved * bells);
        }
    }

    // Where the row and place stand at `phase`, and the delay that
    // reads each place from where its sound was a row ago.
    fn wanted(&self, phase: f64) -> (usize, usize, f64) {
        let bells = self.ring.bells;
        let whole = phase.floor();
        let place = (((phase - whole) * bells as f64) as usize).min(bells - 1);
        let length = course(self.ring.method, bells) as i64;
        // The change that made this row from the one before it.
        let j = (whole as i64 - 1).rem_euclid(length) as usize;
        let came = came_from(change(self.ring.method, bells, j), bells, place);
        let row = (whole as i64).rem_euclid(length) as usize;
        let delay = self.row - (came as f64 - place as f64) * self.stroke;
        (row, place, delay)
    }

    fn read(&self, ch: usize, delay: f64) -> f32 {
        let line = &self.lines[ch];
        let length = line.len();
        let back = delay.clamp(1.0, (length - 2) as f64);
        let whole = back.floor();
        let part = (back - whole) as f32;
        let at = |back: usize| match back <= self.filled {
            true => line[(self.write + length - back) % length],
            false => 0.0,
        };
        let (a, b) = (at(whole as usize), at(whole as usize + 1));
        a + (b - a) * part
    }

    pub fn next(&mut self, dry: [f32; 2]) -> [f32; 2] {
        // Each place gives way to the next over an edge centred on
        // where they meet: the reading is of the past, so the next
        // place can be looked at half an edge early.
        let (row, place, _) = self.wanted(self.phase);
        let (_, _, delay) = self.wanted(self.phase + 0.5 * self.edge * self.step);
        self.at = (row, place);
        if (delay - self.now).abs() > 0.5 {
            // Leaving one place for another.
            self.was = self.now;
            self.now = delay;
            self.left = 0.0;
        } else {
            // A tempo that moves: follow it, with no edge.
            self.now = delay;
        }
        let w = if self.left < 1.0 {
            let w = 0.5 - 0.5 * (std::f64::consts::PI * self.left).cos();
            self.left = (self.left + 1.0 / self.edge).min(1.0);
            w as f32
        } else {
            1.0
        };
        let gain = self.gain.next(if self.ring.frozen {
            1.0
        } else {
            self.ring.fall
        });
        let taken = self.taken.next(if self.ring.frozen { 0.0 } else { 1.0 });
        let mut rung = [0.0f32; 2];
        for (ch, rung) in rung.iter_mut().enumerate() {
            let now = self.read(ch, self.now);
            *rung = if w < 1.0 {
                self.read(ch, self.was) * (1.0 - w) + now * w
            } else {
                now
            };
            // What goes round is what came in and what was rung. The
            // fade between two places never adds up to more than the
            // louder of them, so a frozen ring never grows.
            let length = self.lines[ch].len();
            self.lines[ch][self.write % length] = dry[ch] * taken + *rung * gain;
        }
        // The repeats heard are those that went round: the first is a
        // row after the sound, at one Fall.
        let heard = [rung[0] * gain, rung[1] * gain];
        self.write = (self.write + 1) % self.lines[0].len();
        self.filled = (self.filled + 1).min(self.lines[0].len());
        self.phase += self.step;
        heard
    }

    /// The row of the course and the place now sounding.
    pub fn now(&self) -> (usize, usize) {
        self.at
    }

    pub fn stroke_ms(&self) -> f64 {
        self.stroke / self.rate * 1000.0
    }
}
