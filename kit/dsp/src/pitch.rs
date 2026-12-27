//! Following pitch: what note a voice or an instrument is on, as it
//! plays. The sound is brought down to about 24 kHz, since a note's
//! own pitch tops out near 1 kHz and the cost grows with the square
//! of the rate, and every few milliseconds the newest stretch of it
//! is read by YIN (de Cheveigné and Kawahara, 2002): the shortest
//! lag at which the sound repeats itself well enough is its period.
//!
//! This is the plain method with one fixed set of choices, and it is
//! meant to be: a steady, honest reading for an effect to follow. It
//! does not try to hear a note the instant it starts, to tell a
//! string's octave from its fundamental, to find hits, or to turn
//! readings into notes. A plugin that needs one of those builds it on
//! top; the reading and how sure it is are what there is to build on.
//!
//! `soon` asks for more of it, and is a different reading rather than a
//! better setting of the same one, so a plugin that has shipped with the
//! plain one keeps it. Three stretches are read and not one, so a high
//! note is known once two of the longest period of *its* stretch have
//! come; every lag the sound comes near to repeating at is weighed
//! against what the last readings were, so one bad reading in a breathy
//! voice is passed over (the forward half of what pYIN does, Mauch and
//! Dixon, 2014); and a lag at which only the even harmonics repeat is
//! not taken for the note.
//!
//! Nothing here allocates after `new`. A reading costs a few tens of
//! microseconds and falls on one sample in every `HOP`.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

// The rate the reading is made at, near enough.
const TARGET_HZ: f32 = 24_000.0;
// The filter's corner as a share of that rate, under its half.
const CUTOFF: f32 = 0.4;
// A new reading every this many samples at that rate: about 5 ms.
const HOP: usize = 128;
// YIN's own: a dip under this is a period.
const THRESHOLD: f32 = 0.15;
// A stretch quieter than this, as a mean level, is silence.
const SILENT: f32 = 0.005;
// Memory this small is put to nought: numbers that small are slow.
const TINY: f64 = 1e-20;
// How many lags are summed side by side. At 8 and 16 the compiler still
// did them one at a time; at 32 it does not.
const ABREAST: usize = 32;

// The same, for a reading that is to come soon.
const HOP_SOON: usize = 64;
// How many stretches are read, each half as long as the one before.
const SPANS: usize = 3;
// The lags weighed at each reading, the best of them.
const LAGS: usize = 6;
// A lag this far from repeating is not weighed.
const LOOSE: f32 = 0.45;
// What a lag an octave longer has to be better by.
const LONGER: f32 = 0.06;
// What a move of an octave from one reading to the next costs, and the
// most any move does: a note may start anywhere.
const MOVE: (f32, f32) = (0.4, 0.15);
// What it costs to say there is no note, and to change one's mind on it.
const NONE: (f32, f32) = (0.3, 0.05);
// What a dip between two samples may look short of, times its lag
// squared: more than a parabola makes up for, on a note of 30 samples
// with harmonics of four.
const BETWEEN: f32 = 100.0;
// How near to repeating a stretch shorter than the longest has to come,
// to be believed by itself.
const SHORT: f32 = 0.06;

/// One reading of the pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchRead {
    pub hz: f32,
    /// From 0, noise, to 1, a pure note.
    pub sure: f32,
}

// One low-pass stage, its memory in doubles.
#[derive(Debug, Clone, Copy)]
struct Stage {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Stage {
    fn new(cutoff: f32, rate: f32) -> Self {
        let w = TAU * cutoff as f64 / rate as f64;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * FRAC_1_SQRT_2);
        let a0 = 1.0 + alpha;
        let b1 = (1.0 - cos) / a0;
        Self {
            b: [b1 / 2.0, b1, b1 / 2.0],
            a: [-2.0 * cos / a0, (1.0 - alpha) / a0],
            z: [0.0; 2],
        }
    }

    #[inline]
    fn next(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        for z in &mut self.z {
            if z.abs() < TINY {
                *z = 0.0;
            }
        }
        y
    }
}

pub struct Pitch {
    // How many samples in make one read, and where in that count.
    factor: usize,
    phase: usize,
    stages: [Stage; 2],
    rate: f32,
    min_tau: usize,
    max_tau: usize,
    // The newest stretch, oldest first: two of the longest period.
    frame: Vec<f32>,
    filled: usize,
    since: usize,
    // YIN's measure at each lag.
    cmnd: Vec<f32>,
    read: Option<PitchRead>,
    hop: usize,
    soon: Option<Soon>,
}

// A lag the sound might be repeating at: how far from it, and what it
// comes to with every reading before it.
#[derive(Debug, Clone, Copy)]
struct Lag {
    fine: f32,
    off: f32,
    all: f32,
}

const NO_LAG: Lag = Lag {
    fine: 0.0,
    off: 1.0,
    all: f32::INFINITY,
};

// What the readings so far leave standing.
#[derive(Debug, Clone, Copy)]
struct Soon {
    lags: [Lag; LAGS],
    none: f32,
}

impl Soon {
    const fn new() -> Self {
        Self {
            lags: [NO_LAG; LAGS],
            none: 0.0,
        }
    }

    // The lags of this reading are weighed with the last one's, and the
    // one that stands best is what is heard.
    fn weigh(&mut self, mut lags: [Lag; LAGS], shortest: f32) -> Option<Lag> {
        let before = *self;
        for lag in lags.iter_mut().filter(|lag| lag.fine > 0.0) {
            let from = before
                .lags
                .iter()
                .filter(|was| was.fine > 0.0)
                .map(|was| was.all + (MOVE.0 * (lag.fine / was.fine).log2().abs()).min(MOVE.1))
                .fold(before.none + NONE.1, f32::min);
            lag.all = lag.off + LONGER * (lag.fine / shortest).log2().max(0.0) + from;
        }
        let best = |lags: &[Lag; LAGS]| {
            *lags
                .iter()
                .min_by(|a, b| a.all.total_cmp(&b.all))
                .unwrap_or(&NO_LAG)
        };
        let (was, first) = (best(&before.lags).all, best(&lags));
        // What a lag pays for being long is between it and the others,
        // and says nothing of whether there is a note.
        let long = match first.fine > 0.0 {
            true => LONGER * (first.fine / shortest).log2().max(0.0),
            false => 0.0,
        };
        let none = NONE.0 + long + before.none.min(was + NONE.1);
        let least = first.all.min(none);
        lags.iter_mut().for_each(|lag| lag.all -= least);
        (self.lags, self.none) = (lags, none - least);
        (first.all <= none).then_some(first)
    }
}

impl Pitch {
    /// For notes from `lowest_hz` to `highest_hz` at a host's `rate`.
    /// The lower the lowest, the longer a note must have sounded
    /// before it is read (`late`) and the more a reading costs.
    pub fn new(rate: f32, lowest_hz: f32, highest_hz: f32) -> Self {
        let factor = (rate / TARGET_HZ).round().max(1.0) as usize;
        let read_rate = rate / factor as f32;
        let max_tau = ((read_rate / lowest_hz.max(20.0)).ceil() as usize).max(4);
        let min_tau = ((read_rate / highest_hz.max(lowest_hz)).floor() as usize).clamp(2, max_tau);
        Self {
            factor,
            phase: 0,
            stages: [Stage::new(CUTOFF * read_rate, rate); 2],
            rate: read_rate,
            min_tau,
            max_tau,
            frame: vec![0.0; 2 * max_tau],
            filled: 0,
            since: 0,
            cmnd: vec![0.0; max_tau + 2],
            read: None,
            hop: HOP,
            soon: None,
        }
    }

    /// The same, read as soon as the note allows and weighed against the
    /// readings before it: `late_at` says how soon. It reads twice as
    /// often and costs about three times as much.
    pub fn soon(mut self) -> Self {
        (self.hop, self.soon) = (HOP_SOON, Some(Soon::new()));
        self
    }

    pub fn reset(&mut self) {
        self.soon = self.soon.map(|_| Soon::new());
        self.phase = 0;
        self.stages.iter_mut().for_each(|s| s.z = [0.0; 2]);
        self.frame.fill(0.0);
        (self.filled, self.since, self.read) = (0, 0, None);
    }

    /// How many samples of a note, at the host's rate, must have
    /// come before it can be read: two of the longest period. The
    /// reading is of that stretch, so it is about half of this
    /// behind the sound.
    pub fn late(&self) -> usize {
        self.frame.len() * self.factor
    }

    /// The same for a note at `hz`: sooner than `late` for a high one,
    /// where it was asked to be.
    pub fn late_at(&self, hz: f32) -> usize {
        let lag = self.rate / hz.max(1.0);
        let span = match self.soon {
            Some(_) => (0..SPANS)
                .rev()
                .map(|k| self.span(k))
                .find(|&span| lag <= span as f32)
                .unwrap_or(self.max_tau),
            None => self.max_tau,
        };
        2 * span * self.factor
    }

    // The longest lag of each stretch.
    fn span(&self, k: usize) -> usize {
        (self.max_tau >> k).max((2 * self.min_tau).min(self.max_tau))
    }

    /// One sample in; the latest reading out, or `None` while there
    /// is no note: silence, noise, or nothing heard for long enough
    /// yet. It changes about every 5 ms and stands between.
    #[inline]
    pub fn next(&mut self, x: f32) -> Option<PitchRead> {
        self.hear(x).0
    }

    /// The rate the reading is made at.
    pub(crate) fn read_rate(&self) -> f32 {
        self.rate
    }

    /// As `next`, with the sample it was given for that rate, on the one
    /// in every few that makes one.
    #[inline]
    pub(crate) fn hear(&mut self, x: f32) -> (Option<PitchRead>, Option<f32>) {
        let kept = match self.factor {
            1 => Some(x),
            _ => {
                let y = self
                    .stages
                    .iter_mut()
                    .fold(x as f64, |s, stage| stage.next(s));
                self.phase += 1;
                (self.phase >= self.factor).then(|| {
                    self.phase = 0;
                    y as f32
                })
            }
        };
        if let Some(sample) = kept {
            self.take(sample);
        }
        (self.read, kept)
    }

    fn take(&mut self, sample: f32) {
        let n = self.frame.len();
        self.frame.copy_within(1.., 0);
        self.frame[n - 1] = sample;
        self.filled = (self.filled + 1).min(n);
        self.since += 1;
        if self.since >= self.hop {
            self.since = 0;
            self.read = match (self.soon, self.filled == n) {
                (Some(_), _) => self.weighed(),
                (None, true) => self.detect(),
                (None, false) => None,
            };
        }
    }

    // The best lags of the longest stretch that repeats itself, or of a
    // shorter one that does so nearly to the letter: a stretch with the
    // start of a note in it, or two notes, does not, and a shorter one
    // may be all of the new note.
    fn weighed(&mut self) -> Option<PitchRead> {
        let mut heard = [NO_LAG; LAGS];
        for k in 0..SPANS {
            let span = self.span(k);
            if self.filled < 2 * span || (k > 0 && span == self.span(k - 1)) {
                continue;
            }
            if !self.compare(span) {
                continue;
            }
            let lags = self.lags(span);
            let least = lags.iter().map(|lag| lag.off).fold(1.0, f32::min);
            if k == 0 {
                heard = lags;
            }
            if least < SHORT {
                heard = lags;
                break;
            }
        }
        let shortest = self.min_tau as f32;
        let found = self.soon.as_mut()?.weigh(heard, shortest)?;
        Some(PitchRead {
            hz: self.rate / found.fine,
            sure: (1.0 - found.off).max(0.0),
        })
    }

    // The lags at which the measure dips, the `LAGS` lowest of them.
    fn lags(&self, top: usize) -> [Lag; LAGS] {
        let mut lags = [NO_LAG; LAGS];
        for tau in self.min_tau.max(2)..=top {
            let (a, b, c) = (self.cmnd[tau - 1], self.cmnd[tau], self.cmnd[tau + 1]);
            if b >= LOOSE || a < b || c <= b {
                continue;
            }
            let Some(worst) = lags.iter_mut().max_by(|x, y| x.off.total_cmp(&y.off)) else {
                continue;
            };
            // How low it goes between the samples as well as where: a high
            // note's own dip is only a few samples wide, and falls short
            // of the one an octave under it where it is not on one.
            let fine = floor_of(tau, a, b, c);
            let floor = b - 0.25 * (a - c) * (fine - tau as f32);
            let off = (floor - BETWEEN / (tau * tau) as f32).max(0.0);
            if off < worst.off {
                *worst = Lag {
                    fine,
                    off,
                    all: 0.0,
                };
            }
        }
        lags
    }

    fn detect(&mut self) -> Option<PitchRead> {
        let top = self.max_tau;
        if !self.compare(top) {
            return None;
        }
        // The first dip under the threshold, walked down to its
        // floor. Taking the first and not the deepest is what keeps
        // it from dropping an octave.
        let cmnd = &self.cmnd;
        let below = (self.min_tau..=top).find(|&tau| cmnd[tau] < THRESHOLD)?;
        let tau = (below..=top).find(|&tau| cmnd[tau + 1] >= cmnd[tau])?;
        let (a, b, c) = (cmnd[tau - 1], cmnd[tau], cmnd[tau + 1]);
        Some(PitchRead {
            hz: self.rate / floor_of(tau, a, b, c),
            sure: 1.0 - b,
        })
    }

    // YIN's measure of the newest two of `top`, at every lag up to it.
    // False where it is silence.
    fn compare(&mut self, top: usize) -> bool {
        let frame = &self.frame[self.frame.len() - 2 * top..];
        let level = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32).sqrt();
        if level < SILENT {
            return false;
        }
        // The cumulative mean normalised difference at every lag, and
        // one past the last for the walk down a dip.
        let window = frame.len() - top - 1;
        let mut sum = 0.0;
        self.cmnd[0] = 1.0;
        for first in (1..top + 2).step_by(ABREAST) {
            let diffs = differences(frame, window, first);
            for (tau, diff) in (first..top + 2).zip(diffs) {
                sum += diff;
                self.cmnd[tau] = match sum > 0.0 {
                    true => diff * tau as f32 / sum,
                    false => 1.0,
                };
            }
        }
        true
    }
}

// A parabola through the floor of a dip and its neighbours, for a lag
// finer than a sample.
fn floor_of(tau: usize, a: f32, b: f32, c: f32) -> f32 {
    let bend = a - 2.0 * b + c;
    match bend.abs() < f32::EPSILON {
        true => tau as f32,
        false => tau as f32 + 0.5 * (a - c) / bend,
    }
}

// How far the first `window` samples of `frame` are from the samples
// each of ABREAST lags later, from `first` up, as a sum of squares.
// The lags are summed side by side and not one after another: a sum of
// floats has to be added in its own order, which a processor does one
// at a time, but several sums in step it does at once. Each lag's is
// added in the order it always was, so it is the same to the last bit.
// A lag that runs past the end of the frame gives nothing of use, and
// is not asked for.
#[inline]
fn differences(frame: &[f32], window: usize, first: usize) -> [f32; ABREAST] {
    let mut sums = [0.0f32; ABREAST];
    // As far as every one of the lags is inside the frame, and then
    // the few samples on which the last of them are not.
    let whole = window.min((frame.len() + 1).saturating_sub(first + ABREAST));
    for (&x, later) in frame[..whole].iter().zip(frame[first..].windows(ABREAST)) {
        // Its length said, so that all of them are done as one.
        let Ok(later) = <&[f32; ABREAST]>::try_from(later) else {
            break;
        };
        for k in 0..ABREAST {
            let off = x - later[k];
            sums[k] += off * off;
        }
    }
    for (j, &x) in frame[..window].iter().enumerate().skip(whole) {
        for (sum, y) in sums.iter_mut().zip(&frame[(first + j).min(frame.len())..]) {
            *sum += (x - y) * (x - y);
        }
    }
    sums
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn lags_summed_side_by_side_are_each_the_plain_sum_to_the_last_bit() {
        // Frames of the sizes the plugins ask for and a few odd ones,
        // and every lag a reading looks at.
        for top in [4, 5, 16, 47, 292, 345] {
            let frame = noise(2 * top);
            let window = frame.len() - top - 1;
            for first in (1..top + 2).step_by(ABREAST) {
                let diffs = differences(&frame, window, first);
                for (tau, got) in (first..top + 2).zip(diffs) {
                    let mut want = 0.0f32;
                    for j in 0..window {
                        want += (frame[j] - frame[j + tau]) * (frame[j] - frame[j + tau]);
                    }
                    assert_eq!(got.to_bits(), want.to_bits(), "{top}, lag {tau}");
                }
            }
        }
    }

    // What one reading costs: `DAP_MEASURE=1 cargo test --release -p
    // kit-dsp what_a_reading_costs -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_a_reading_costs() {
        for lowest in [70.0, 82.4, 98.0] {
            let mut pitch = Pitch::new(48_000.0, lowest, 1200.0);
            readings(&mut pitch, &voice(220.0, 48_000.0, 24_000));
            let mut took: Vec<f64> = (0..200)
                .map(|_| {
                    let at = std::time::Instant::now();
                    std::hint::black_box(pitch.detect());
                    at.elapsed().as_secs_f64() * 1e6
                })
                .collect();
            took.sort_by(f64::total_cmp);
            println!("from {lowest} Hz: {:.1} microseconds", took[100]);
        }
        // A second of a voice, whole, as a share of a core.
        for asked in [false, true] {
            let mut pitch = Pitch::new(48_000.0, 70.0, 1100.0);
            if asked {
                pitch = pitch.soon();
            }
            let sound = voice(110.0, 48_000.0, 480_000);
            let at = std::time::Instant::now();
            for x in &sound {
                std::hint::black_box(pitch.next(*x));
            }
            let share = at.elapsed().as_secs_f64() * 10.0;
            println!("following, soon {asked}: {share:.2}% of a core");
        }
    }

    type Wave = fn(f32, f32, usize) -> Vec<f32>;

    fn sine(hz: f32, rate: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| 0.5 * (TAU * hz * i as f32 / rate).sin())
            .collect()
    }

    // Eight harmonics falling off as 1/n with scattered phases, nearer
    // a sung vowel than a sine. Partials over half the rate are left
    // out.
    fn voice(hz: f32, rate: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| {
                let t = i as f32 / rate;
                (1..=8)
                    .filter(|&n| hz * (n as f32) < rate / 2.0)
                    .map(|n| {
                        let n = n as f32;
                        (TAU * hz * n * t + n * 1.3).sin() * 0.3 / n
                    })
                    .sum()
            })
            .collect()
    }

    fn noise(len: usize) -> Vec<f32> {
        (0..len)
            .scan(0x1234_5678_u32, |seed, _| {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                Some((*seed >> 8) as f32 / (1 << 23) as f32 - 1.0)
            })
            .map(|s| s * 0.3)
            .collect()
    }

    fn cents(hz: f32, want: f32) -> f32 {
        1200.0 * (hz / want).log2()
    }

    // Every reading `sound` gives, in order.
    fn readings(pitch: &mut Pitch, sound: &[f32]) -> Vec<Option<PitchRead>> {
        sound.iter().map(|x| pitch.next(*x)).collect()
    }

    #[test]
    fn a_note_is_read_within_five_cents_at_every_rate() {
        let waves: [(&str, Wave); 2] = [("sine", sine), ("voice", voice)];
        let notes = [
            80.0, 110.0, 146.83, 220.0, 261.63, 440.0, 659.25, 880.0, 1000.0,
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for (name, wave) in waves {
                for hz in notes {
                    let mut pitch = Pitch::new(rate, 70.0, 1100.0);
                    let sound = wave(hz, rate, (rate * 0.2) as usize);
                    let last = readings(&mut pitch, &sound).pop().flatten();
                    let read = last.unwrap_or_else(|| panic!("{name} {hz} Hz at {rate}: none"));
                    let off = cents(read.hz, hz);
                    assert!(
                        off.abs() < 5.0,
                        "{name} {hz} Hz at {rate}: {} Hz, {off:.2} cents",
                        read.hz
                    );
                    assert!(read.sure > 0.85, "{name} {hz} Hz at {rate}: {}", read.sure);
                }
            }
        }
    }

    #[test]
    fn a_voice_is_never_read_an_octave_off_while_it_holds() {
        let rate = 48_000.0;
        for hz in [98.0, 196.0, 392.0, 784.0] {
            let mut pitch = Pitch::new(rate, 70.0, 1100.0);
            let sound = voice(hz, rate, rate as usize);
            for (i, read) in readings(&mut pitch, &sound).iter().enumerate() {
                if let Some(read) = read {
                    assert!(
                        cents(read.hz, hz).abs() < 50.0,
                        "{hz} Hz at sample {i}: {}",
                        read.hz
                    );
                }
            }
        }
    }

    #[test]
    fn silence_noise_and_a_whisper_of_a_note_are_no_note() {
        let rate = 48_000.0;
        let n = rate as usize / 2;
        let cases = [
            ("silence", vec![0.0; n]),
            (
                "under the gate",
                sine(440.0, rate, n).iter().map(|s| s * 0.001).collect(),
            ),
            ("noise", noise(n)),
        ];
        for (name, sound) in cases {
            let mut pitch = Pitch::new(rate, 70.0, 1100.0);
            let heard = readings(&mut pitch, &sound);
            assert!(heard.iter().all(Option::is_none), "{name}");
        }
    }

    #[test]
    fn a_note_is_read_once_it_has_sounded_for_two_of_the_longest_period() {
        let rate = 48_000.0;
        let mut pitch = Pitch::new(rate, 70.0, 1100.0);
        // Two periods of 70 Hz is 29 ms; a reading comes every 5 ms.
        assert!(pitch.late() <= (rate * 0.030) as usize, "{}", pitch.late());
        let sound = voice(220.0, rate, rate as usize / 4);
        let first = readings(&mut pitch, &sound)
            .iter()
            .position(Option::is_some)
            .expect("read");
        assert!(
            first >= pitch.late() - 2,
            "read at {first}, before it could be"
        );
        assert!(
            first <= pitch.late() + (rate * 0.006) as usize,
            "read at {first}, late is {}",
            pitch.late()
        );
    }

    #[test]
    fn a_note_that_stops_stops_being_read_and_reset_forgets_it() {
        let rate = 48_000.0;
        let mut pitch = Pitch::new(rate, 70.0, 1100.0);
        let note = voice(330.0, rate, rate as usize / 4);
        assert!(readings(&mut pitch, &note).pop().flatten().is_some());
        let quiet = vec![0.0; rate as usize / 4];
        assert!(readings(&mut pitch, &quiet).pop().flatten().is_none());
        readings(&mut pitch, &note);
        pitch.reset();
        assert_eq!(pitch.next(0.0), None);
    }

    #[test]
    fn a_glide_is_followed_as_it_moves() {
        // A voice sliding an octave up over a second: each reading is
        // within a semitone of where the glide was a little before.
        let rate = 48_000.0;
        let n = rate as usize;
        let mut phase = 0.0f32;
        let hz_at = |i: usize| 220.0 * 2.0f32.powf(i as f32 / n as f32);
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                phase += hz_at(i) / rate;
                (1..=4)
                    .map(|k| (TAU * phase * k as f32).sin() * 0.3 / k as f32)
                    .sum()
            })
            .collect();
        let mut pitch = Pitch::new(rate, 70.0, 1100.0);
        let behind = pitch.late() / 2;
        let mut read = 0;
        for (i, heard) in readings(&mut pitch, &sound).iter().enumerate() {
            if let Some(heard) = heard {
                read += 1;
                let then = hz_at(i.saturating_sub(behind));
                assert!(
                    cents(heard.hz, then).abs() < 100.0,
                    "sample {i}: {} against {then}",
                    heard.hz
                );
            }
        }
        assert!(read > n * 9 / 10, "read {read} of {n}");
    }

    fn soon(rate: f32) -> Pitch {
        Pitch::new(rate, 70.0, 1100.0).soon()
    }

    // How much of the time `sound` is read within a semitone of `hz`,
    // and how much of it as another note.
    fn right_and_wrong(pitch: &mut Pitch, sound: &[f32], hz: f32) -> (f32, f32) {
        let all = sound.len() as f32;
        let heard = readings(pitch, sound);
        let near = |read: &PitchRead| cents(read.hz, hz).abs() < 100.0;
        let read = heard.iter().flatten().count() as f32;
        let right = heard.iter().flatten().filter(|r| near(r)).count() as f32;
        (right / all, (read - right) / all)
    }

    #[test]
    fn asked_to_be_soon_a_high_note_is_read_in_a_few_milliseconds() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (hz, within) in [
                (300.0, 0.0115),
                (440.0, 0.0115),
                (880.0, 0.0115),
                (150.0, 0.019),
            ] {
                let mut pitch = soon(rate);
                let sound = voice(hz, rate, rate as usize / 4);
                let first = readings(&mut pitch, &sound)
                    .iter()
                    .position(|read| read.is_some_and(|r| cents(r.hz, hz).abs() < 50.0))
                    .expect("read") as f32
                    / rate;
                assert!(first <= within, "{hz} Hz at {rate}: {first} s");
                assert!(pitch.late_at(hz) as f32 <= within * rate);
            }
        }
        // The plain one waits as long for every note.
        let plain = Pitch::new(48_000.0, 70.0, 1100.0);
        assert_eq!(plain.late_at(880.0), plain.late());
        assert_eq!(soon(48_000.0).late_at(75.0), plain.late());
    }

    #[test]
    fn asked_to_be_soon_it_is_as_near_and_never_an_octave_off_from_the_first() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for hz in [
                75.0, 82.4, 98.0, 110.0, 123.5, 146.8, 196.0, 293.7, 440.0, 784.0, 1000.0,
            ] {
                for wave in [sine as Wave, voice] {
                    let mut pitch = soon(rate);
                    let heard = readings(&mut pitch, &wave(hz, rate, rate as usize / 2));
                    let last = heard.last().copied().flatten().expect("read");
                    let off = cents(last.hz, hz);
                    assert!(off.abs() < 5.0, "{hz} Hz at {rate}: {off} cents");
                    for (i, read) in heard.iter().enumerate() {
                        let Some(read) = read else { continue };
                        assert!(
                            cents(read.hz, hz).abs() < 100.0,
                            "{hz} Hz at {rate}, sample {i}: {}",
                            read.hz
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_breathy_voice_is_followed_where_one_reading_by_itself_loses_it() {
        // Breath that is heard, and breath nearly as loud as the voice.
        let rate = 48_000.0;
        for (hz, breath) in [
            (110.0, 1.0),
            (110.0, 1.2),
            (220.0, 1.2),
            (330.0, 1.2),
            (220.0, 1.5),
            (330.0, 1.5),
        ] {
            let sound: Vec<f32> = voice(hz, rate, rate as usize * 2)
                .iter()
                .zip(noise(rate as usize * 2))
                .map(|(a, b)| a + b * breath)
                .collect();
            let (right, wrong) = right_and_wrong(&mut soon(rate), &sound, hz);
            let (plain, _) = right_and_wrong(&mut Pitch::new(rate, 70.0, 1100.0), &sound, hz);
            assert!(right > 0.95, "{hz} Hz, breath {breath}: {right} read right");
            assert!(wrong < 0.01, "{hz} Hz, breath {breath}: {wrong} read wrong");
            assert!(
                breath < 1.2 || plain < 0.5,
                "{hz} Hz, breath {breath}: the plain reading has {plain} of it"
            );
        }
    }

    #[test]
    fn a_string_whose_octave_is_the_louder_is_read_as_its_note() {
        // The second harmonic 12 dB over the first, and nothing else odd
        // but a little of the third.
        let rate = 48_000.0;
        for hz in [82.4, 110.0, 196.0] {
            let sound: Vec<f32> = (0..rate as usize)
                .map(|i| {
                    let turn = TAU * hz * i as f32 / rate;
                    0.1 * turn.sin() + 0.4 * (2.0 * turn).sin() + 0.05 * (3.0 * turn).sin()
                })
                .collect();
            let (right, wrong) = right_and_wrong(&mut soon(rate), &sound, hz);
            assert!(right > 0.95 && wrong < 0.01, "{hz} Hz: {right}, {wrong}");
        }
    }

    #[test]
    fn a_note_that_leaps_is_followed_at_once_either_way() {
        let rate = 48_000.0;
        for (from, to) in [
            (220.0, 440.0),
            (440.0, 220.0),
            (196.0, 293.7),
            (600.0, 150.0),
        ] {
            let n = rate as usize / 4;
            let mut pitch = soon(rate);
            readings(&mut pitch, &voice(from, rate, n));
            let there = readings(&mut pitch, &voice(to, rate, n))
                .iter()
                .position(|r| r.is_some_and(|r| cents(r.hz, to).abs() < 50.0))
                .expect("followed") as f32
                / rate;
            assert!(there < 0.030, "{from} to {to}: {there} s");
        }
    }

    #[test]
    fn asked_to_be_soon_silence_and_noise_are_still_no_note() {
        let rate = 48_000.0;
        let n = rate as usize;
        for (name, sound) in [("silence", vec![0.0; n]), ("noise", noise(n))] {
            let heard = readings(&mut soon(rate), &sound);
            let read = heard.iter().flatten().count() as f32 / n as f32;
            assert!(read < 0.005, "{name}: {read}");
        }
        let mut pitch = soon(rate);
        readings(&mut pitch, &voice(220.0, rate, n / 4));
        assert!(
            readings(&mut pitch, &vec![0.0; n / 4])
                .pop()
                .flatten()
                .is_none()
        );
        readings(&mut pitch, &voice(220.0, rate, n / 4));
        pitch.reset();
        assert_eq!(pitch.next(0.0), None);
    }
}
