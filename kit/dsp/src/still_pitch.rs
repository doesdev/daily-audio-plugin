//! Whether what is played is standing still: `Pitch` and `Stillness`
//! with the two things they do not hear between them, a note struck
//! again on the pitch it had, and a chord.
//!
//! A strike is a level that comes up, within about 20 ms, past the most
//! it had been over the tenth of a second before. Held against the most
//! and not against the moment before, the beating of two notes of a chord
//! is no strike, and nor is a tremolo.
//!
//! A chord is held for as long as most of what sounds was there before:
//! its partials are looked for in frames of about 85 ms and each is
//! looked for among those already standing, within Steady. Which notes
//! they make is not worked out, because nothing here needs to know it.

use crate::partials::{PartialShape, find_partials};
use crate::{Frames, Pitch, PitchRead, STILL_SURE, Stillness};

/// What is listened for: one note, or all that sound at once. In this
/// order on a plugin's Hears.
pub const HEARS_ONE: usize = 0;
pub const HEARS_CHORDS: usize = 1;

/// How far a level must come up for a note to have been struck again, in
/// dB, by the choice in Struck again: the first is never.
pub const STRIKES_DB: [Option<f32>; 4] = [None, Some(12.0), Some(6.0), Some(3.0)];

// A strike's level is read every so often, over a few of those, and held
// against the most there was from the one to the other of these many ago.
const BEAT_MS: f32 = 2.5;
const OVER: usize = 4;
const AGO: std::ops::Range<usize> = 8..48;
// As quiet as this, as a mean of squares, nothing has been struck.
const SILENCE: f64 = 2.5e-5;

const FRAME_MS: f32 = 85.0;
// The partials looked at, and how many may be standing.
const PARTIALS: usize = 16;
const STANDING: usize = 32;
const PARTIAL: PartialShape = PartialShape {
    highest_hz: 2_500.0,
    floor: 0.05,
    silence: 0.003,
    neighbours: 4.0,
    sidelobe: 8.0,
};
// How much of what sounds must have been standing for it to be held: a
// note put on top of a chord of three leaves it held, and another chord
// that shares a note with it does not.
const MOST: f64 = 0.6;
// What is new must be this much of the most that has sounded over the
// last few frames for anything to have moved: a chord cut off dead leaves
// a frame of its own ending, which is spread over pitches it never had.
const NEWS: f64 = 0.3;
// What is new is in a quarter more of each frame than of the last, so it
// has not been standing until it has filled one.
const FILLS: usize = 5;
// How near a peak's pitch can be told, in bins, however small Steady is.
const NEAR_BINS: f64 = 0.15;
// How long what is gone may be away and still have been standing.
const FORGET_SECS: f64 = 0.5;
// A standing partial drifts with what is found, as a note's middle does.
const DRIFT_SECS: f64 = 0.4;

struct Strike {
    every: usize,
    since: usize,
    sum: f64,
    // The last beats' own, and the levels over `OVER` of them.
    beats: [f64; OVER],
    levels: [f64; AGO.end],
    at: usize,
}

impl Strike {
    fn new(rate: f32) -> Self {
        Self {
            every: ((rate * BEAT_MS * 0.001) as usize).max(1),
            since: 0,
            sum: 0.0,
            beats: [0.0; OVER],
            levels: [0.0; AGO.end],
            at: 0,
        }
    }

    fn reset(&mut self) {
        (self.since, self.sum, self.at) = (0, 0.0, 0);
        self.beats.fill(0.0);
        self.levels.fill(0.0);
    }

    // Whether a note was struck, `by` dB up, as of this sample.
    fn next(&mut self, x: f32, by: f32) -> bool {
        self.sum += (x * x) as f64;
        self.since += 1;
        if self.since < self.every {
            return false;
        }
        self.beats[self.at % OVER] = self.sum / self.every as f64;
        (self.since, self.sum) = (0, 0.0);
        let now = self.beats.iter().sum::<f64>() / OVER as f64;
        self.levels[self.at % AGO.end] = now;
        let before = AGO
            .map(|ago| self.levels[(self.at + AGO.end - ago) % AGO.end])
            .fold(SILENCE, f64::max);
        // Whole turns of both rings, so it never grows past counting.
        self.at = (self.at + 1) % (OVER * AGO.end);
        now > before * 10f64.powf(by as f64 / 10.0)
    }
}

#[derive(Clone, Copy, Default)]
struct Stood {
    cents: f64,
    // How many frames it has been there for.
    age: usize,
    // How many frames it has been away for.
    away: usize,
}

struct Chord {
    frames: Frames,
    rate: f64,
    sizes: Vec<f64>,
    peaks: Vec<(f64, f64)>,
    found: [(f64, f64); PARTIALS],
    standing: [Stood; STANDING],
    count: usize,
    // How much sounded in each of the last frames.
    sounded: [f64; FILLS],
}

// What the newest frame had in it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Heard {
    Nothing,
    Held,
    Moved,
}

impl Chord {
    fn new(rate: f32) -> Self {
        let frames = Frames::listening(Frames::size_for(rate, FRAME_MS), 0);
        let half = frames.size() / 2;
        Self {
            sizes: vec![0.0; half + 1],
            peaks: Vec::with_capacity(half),
            frames,
            rate: rate as f64,
            found: [(0.0, 0.0); PARTIALS],
            standing: [Stood::default(); STANDING],
            count: 0,
            sounded: [0.0; FILLS],
        }
    }

    fn reset(&mut self) {
        self.frames.reset();
        self.count = 0;
        self.sounded.fill(0.0);
    }

    // What the newest frame says, on the sample one is ready.
    fn next(&mut self, x: f32, steady: f64) -> Option<Heard> {
        let size = self.frames.size() as f64;
        let bin = self.rate / size;
        let (sizes, peaks, found) = (&mut self.sizes, &mut self.peaks, &mut self.found);
        let mut count = None;
        self.frames.listen(x, |spectra| {
            let (re, im) = spectra.first;
            let scale = std::f64::consts::PI / size;
            for ((s, re), im) in sizes.iter_mut().zip(re.iter()).zip(im.iter()) {
                *s = re.hypot(*im) * scale;
            }
            count = Some(find_partials(sizes, peaks, found, bin, &PARTIAL));
        });
        count.map(|count| self.weigh(count, steady, bin))
    }

    fn weigh(&mut self, count: usize, steady: f64, bin: f64) -> Heard {
        self.sounded.rotate_right(1);
        self.sounded[0] = self.found[..count].iter().map(|(_, tall)| tall).sum();
        if count == 0 {
            return Heard::Nothing;
        }
        let all = self.sounded[0];
        let most = self.sounded.iter().fold(0.0f64, |m, s| m.max(*s));
        let step = self.frames.step() as f64 / self.rate;
        let drift = 1.0 - (-step / DRIFT_SECS).exp();
        let first = self.count == 0;
        let mut known = 0.0;
        let mut new = [0.0; PARTIALS];
        let mut news = 0;
        self.standing[..self.count]
            .iter_mut()
            .for_each(|stood| (stood.away, stood.age) = (stood.away + 1, stood.age + 1));
        for &(hz, tall) in &self.found[..count] {
            let cents = 1200.0 * (hz / 440.0).log2();
            let near = steady.max(1200.0 * (NEAR_BINS * bin / hz).ln_1p() / std::f64::consts::LN_2);
            let stood = self.standing[..self.count]
                .iter_mut()
                .min_by(|a, b| (a.cents - cents).abs().total_cmp(&(b.cents - cents).abs()))
                .filter(|stood| (stood.cents - cents).abs() <= near);
            match stood {
                Some(stood) => {
                    stood.cents += (cents - stood.cents) * drift;
                    stood.away = 0;
                    if stood.age >= FILLS {
                        known += tall;
                    }
                }
                None => {
                    new[news] = cents;
                    news += 1;
                }
            }
        }
        let held = known >= all * MOST;
        // Less of what was, and nothing in its place: it is ending.
        if !held && !first && all - known < most * NEWS {
            return Heard::Held;
        }
        // What moved starts again from what sounds now.
        if !held {
            self.count = 0;
            for i in 0..count {
                self.stand(1200.0 * (self.found[i].0 / 440.0).log2(), FILLS);
            }
        } else {
            let long = (FORGET_SECS / step) as usize;
            let mut kept = 0;
            for i in 0..self.count {
                if self.standing[i].away <= long {
                    self.standing[kept] = self.standing[i];
                    kept += 1;
                }
            }
            self.count = kept;
            new[..news].iter().for_each(|&cents| self.stand(cents, 0));
        }
        match held || first {
            true => Heard::Held,
            false => Heard::Moved,
        }
    }

    fn stand(&mut self, cents: f64, age: usize) {
        if self.count < STANDING {
            self.standing[self.count] = Stood {
                cents,
                age,
                away: 0,
            };
            self.count += 1;
        }
    }
}

/// How still what is played is standing, from 0 (it has just moved) to 1
/// (it has held for Settle), and the pitch it is on.
pub struct StillPitch {
    pitch: Pitch,
    stillness: Stillness,
    strike: Strike,
    chord: Chord,
    heard: Heard,
    read: Option<PitchRead>,
    // As set.
    steady: f64,
    hears: usize,
    by: Option<f32>,
}

impl StillPitch {
    /// For notes from `lowest_hz` to `highest_hz`, as `Pitch::new`.
    pub fn new(rate: f32, lowest_hz: f32, highest_hz: f32) -> Self {
        let pitch = Pitch::new(rate, lowest_hz, highest_hz);
        let read_rate = pitch.read_rate();
        Self {
            stillness: Stillness::new(rate),
            strike: Strike::new(read_rate),
            chord: Chord::new(read_rate),
            pitch,
            heard: Heard::Nothing,
            read: None,
            steady: 50.0,
            hears: HEARS_ONE,
            by: None,
        }
    }

    pub fn reset(&mut self) {
        self.pitch.reset();
        self.stillness.reset();
        self.strike.reset();
        self.chord.reset();
        (self.heard, self.read) = (Heard::Nothing, None);
    }

    /// Settle, Let go, Steady and In rests as `Stillness::set` has them.
    pub fn set(&mut self, settle_ms: f32, let_go_ms: f32, steady_cents: f32, rests: usize) {
        self.stillness
            .set(settle_ms, let_go_ms, steady_cents, rests);
        self.steady = steady_cents.max(0.0) as f64;
    }

    /// What is listened for (`HEARS_ONE` or `HEARS_CHORDS`), and which of
    /// `STRIKES_DB` starts a note again.
    pub fn listen(&mut self, hears: usize, struck: usize) {
        if hears != self.hears {
            self.chord.reset();
            self.heard = Heard::Nothing;
            self.hears = hears;
        }
        self.by = STRIKES_DB.get(struck).copied().flatten();
    }

    /// How still it is now, as of the last sample.
    pub fn get(&self) -> f32 {
        self.stillness.get()
    }

    /// The pitch it is on, when there is one that is sure. Of a chord it
    /// is whichever note stands out.
    pub fn pitch(&self) -> Option<PitchRead> {
        self.read.filter(|read| read.sure >= STILL_SURE)
    }

    /// One sample: the stillness now.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let (read, taken) = self.pitch.hear(x);
        self.read = read;
        let mut moved = false;
        if let Some(x) = taken {
            moved = self.by.is_some_and(|by| self.strike.next(x, by));
            if self.hears == HEARS_CHORDS
                && let Some(heard) = self.chord.next(x, self.steady)
            {
                moved |= heard == Heard::Moved;
                self.heard = heard;
            }
        }
        if moved {
            self.stillness.again();
        }
        match self.hears {
            HEARS_CHORDS => self.stillness.count(self.heard != Heard::Nothing),
            _ => self.stillness.next(read),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{REST_KEEP, REST_MOVING};
    use std::f32::consts::TAU;

    const RATE: f32 = 48_000.0;

    // Notes that ring as a string does, each at its pitch from its moment:
    // four partials, down by half every `half` seconds.
    fn rung(notes: &[(f32, f32)], half: f32, seconds: f32, rate: f32) -> Vec<f32> {
        (0..(seconds * rate) as usize)
            .map(|i| {
                let t = i as f32 / rate;
                notes
                    .iter()
                    .filter(|(_, from)| t >= *from)
                    .map(|(hz, from)| {
                        let since = t - from;
                        let wave: f32 = (1..5)
                            .map(|n| (TAU * hz * n as f32 * since).sin() / n as f32)
                            .sum();
                        0.15 * wave * (since / 0.003).min(1.0) * 0.5f32.powf(since / half)
                    })
                    .sum()
            })
            .collect()
    }

    // How still it is at each of `times`, with Settle half a second.
    fn at_times(still: &mut StillPitch, sound: &[f32], times: &[f32], rate: f32) -> Vec<f32> {
        let all: Vec<f32> = sound.iter().map(|&x| still.next(x)).collect();
        times.iter().map(|t| all[(t * rate) as usize]).collect()
    }

    fn made(rate: f32, hears: usize, struck: usize) -> StillPitch {
        let mut still = StillPitch::new(rate, 100.0, 1200.0);
        still.set(500.0, 60.0, 60.0, REST_KEEP);
        still.listen(hears, struck);
        still
    }

    // What each way of listening costs: `cargo test --release -p kit-dsp
    // what_listening_costs -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_listening_costs() {
        for rate in [48_000.0, 96_000.0] {
            let sound = rung(&TRIAD, 3.0, 4.0, rate);
            for (hears, struck) in [(HEARS_ONE, 0), (HEARS_ONE, 2), (HEARS_CHORDS, 2)] {
                let mut still = made(rate, hears, struck);
                let mut worst = 0.0f64;
                let began = std::time::Instant::now();
                for block in sound.chunks(16) {
                    let at = std::time::Instant::now();
                    block.iter().for_each(|&x| {
                        std::hint::black_box(still.next(x));
                    });
                    worst = worst.max(at.elapsed().as_secs_f64());
                }
                let all = began.elapsed().as_secs_f64() / 4.0 * 100.0;
                let worst = worst * rate as f64 / 16.0 * 100.0;
                println!("{rate} {hears} {struck}: {all:.2}% of a core, worst block {worst:.0}%");
            }
        }
    }

    const TRIAD: [(f32, f32); 3] = [(196.0, 0.0), (246.9, 0.0), (293.7, 0.0)];

    #[test]
    fn a_note_struck_again_on_its_pitch_starts_the_count_again_when_asked() {
        // The second leaves the first damped, as a string struck again is.
        let one = |from: f32| rung(&[(220.0, from)], 0.6, 2.0, RATE);
        let again: Vec<f32> = one(0.0)
            .iter()
            .zip(one(1.0))
            .enumerate()
            .map(|(i, (a, b))| if i < 48_000 { *a } else { b })
            .collect();
        for (struck, want) in [(0, 0.95..1.01), (1, 0.0..0.4), (2, 0.0..0.4), (3, 0.0..0.4)] {
            // Twice as loud again is 6 dB and no more, so 12 is not met
            // by it: the note has rung down 10 dB by then.
            let mut still = made(RATE, HEARS_ONE, struck);
            let read = at_times(&mut still, &again, &[0.95, 1.15, 1.9], RATE);
            assert!(read[0] > 0.99, "{struck}: held before it, {read:?}");
            assert!(read[2] > 0.99, "{struck}: held after it, {read:?}");
            match STRIKES_DB[struck] {
                Some(12.0) => assert!(read[1] > 0.95, "10 dB is under 12: {read:?}"),
                _ => assert!(want.contains(&read[1]), "{struck}: {read:?}"),
            }
        }
    }

    #[test]
    fn the_beating_of_a_chord_and_a_tremolo_are_no_strikes() {
        let beating = rung(&[(131.0, 0.0), (165.0, 0.0), (98.0, 0.0)], 3.0, 2.0, RATE);
        let tremolo: Vec<f32> = rung(&[(220.0, 0.0)], 50.0, 2.0, RATE)
            .iter()
            .enumerate()
            .map(|(i, x)| x * (0.7 + 0.3 * (TAU * 5.0 * i as f32 / RATE).sin()))
            .collect();
        for (name, sound) in [("beating", beating), ("tremolo", tremolo)] {
            let mut strike = Strike::new(RATE);
            let struck = sound
                .iter()
                .enumerate()
                .filter(|&(i, &x)| strike.next(x, 6.0) && i > 9600)
                .count();
            assert_eq!(struck, 0, "{name}");
        }
    }

    #[test]
    fn a_chord_that_rings_is_held_and_another_lets_it_go() {
        // To one that shares a note with it, at every rate.
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let one = rung(&TRIAD, 1.5, 1.5, rate);
            let other = rung(&[(174.6, 0.0), (220.0, 0.0), (293.7, 0.0)], 1.5, 1.0, rate);
            let sound = [one, other].concat();
            let mut still = made(rate, HEARS_CHORDS, 0);
            let read = at_times(&mut still, &sound, &[0.9, 1.45, 1.7, 2.4], rate);
            assert!(read[0] > 0.99 && read[1] > 0.99, "{rate}: held {read:?}");
            assert!(read[2] < 0.45, "{rate}: let go {read:?}");
            assert!(read[3] > 0.99, "{rate}: held again {read:?}");
        }
    }

    #[test]
    fn a_note_put_on_top_of_a_chord_leaves_it_held() {
        let sound = rung(
            &[TRIAD[0], TRIAD[1], TRIAD[2], (392.0, 1.2)],
            2.5,
            2.0,
            RATE,
        );
        let mut still = made(RATE, HEARS_CHORDS, 0);
        let all: Vec<f32> = sound.iter().map(|&x| still.next(x)).collect();
        let least = all[52_000..].iter().fold(1.0f32, |m, s| m.min(*s));
        assert!(least > 0.99, "{least}");
    }

    #[test]
    fn a_chord_that_slides_is_moving_and_one_that_wavers_is_held() {
        // The three notes together, `cents` from where they started.
        let bent = |cents: fn(f32) -> f32| -> Vec<f32> {
            let mut phases = [0.0f32; 3];
            (0..96_000)
                .map(|i| {
                    let by = 2f32.powf(cents(i as f32 / RATE) / 1200.0);
                    phases
                        .iter_mut()
                        .zip(TRIAD)
                        .map(|(phase, (hz, _))| {
                            *phase = (*phase + hz * by / RATE).fract();
                            0.15 * ((TAU * *phase).sin() + 0.5 * (TAU * 2.0 * *phase).sin())
                        })
                        .sum()
                })
                .collect()
        };
        let read =
            |sound: &[f32]| at_times(&mut made(RATE, HEARS_CHORDS, 0), sound, &[1.9], RATE)[0];
        let wavers = read(&bent(|t| 25.0 * (TAU * 5.5 * t).sin()));
        assert!(wavers > 0.99, "25 cents of vibrato: {wavers}");
        // An octave a second.
        let slides = read(&bent(|t| 1200.0 * t));
        assert!(slides < 0.4, "a slide: {slides}");
    }

    #[test]
    fn when_a_chord_stops_in_rests_says_what_follows() {
        let sound = [rung(&TRIAD, 2.0, 1.2, RATE), vec![0.0; 38_400]].concat();
        for (rests, want) in [(REST_KEEP, 0.99..1.01), (REST_MOVING, 0.0..0.05)] {
            let mut still = made(RATE, HEARS_CHORDS, 0);
            still.set(500.0, 60.0, 60.0, rests);
            let read = at_times(&mut still, &sound, &[1.95], RATE)[0];
            assert!(want.contains(&read), "{rests}: {read}");
        }
    }

    #[test]
    fn as_it_comes_it_is_the_pitch_and_the_stillness_to_the_bit() {
        let sound = rung(&[(220.0, 0.0), (247.0, 1.0)], 0.7, 2.0, RATE);
        let mut still = made(RATE, HEARS_ONE, 0);
        let mut pitch = Pitch::new(RATE, 100.0, 1200.0);
        let mut plain = Stillness::new(RATE);
        plain.set(500.0, 60.0, 60.0, REST_KEEP);
        for &x in &sound {
            assert_eq!(still.next(x).to_bits(), plain.next(pitch.next(x)).to_bits());
        }
    }
}
