//! Moving pitch: one voice or one instrument made higher or lower as
//! it plays, with its character left where it was. Short grains, two
//! periods long, are cut from the sound and laid back down closer
//! together or further apart than they were cut (Lent, 1989; Moulines
//! and Charpentier's TD-PSOLA, 1990). The spacing sets the pitch; what
//! is inside a grain, which is the throat or the body of the
//! instrument, is not stretched.
//!
//! The period comes from `Pitch`, the kit's own follower, so this is
//! for one note at a time: a voice, a bass, a lead. With no note to
//! follow, or asked for no change, what comes out is what went in,
//! `late()` samples on.
//!
//! The throat can be moved by itself: what is inside each grain is read
//! faster or slower than it was sung, which takes the bumps of the
//! spectrum up or down and leaves the note where the spacing puts it.
//!
//! `soon` is for playing through. A grain is begun before the pulse it
//! will be cut round has come, where the last one says it will be, so
//! the sound is three quarters of the longest period late and not two
//! of them: 11 ms for a voice down to 70 Hz, 5 ms for one down to 165.
//!
//! This is a base on purpose. What the ratio should be (a scale, a note
//! to pull to, how fast to get there) is the plugin's to decide, and
//! `heard` is the note to decide it by. Nothing here allocates after
//! `new`.

use crate::{Pitch, PitchRead};

/// The least and the most the pitch is moved, as a ratio: an octave
/// either way.
pub const SHIFT: (f32, f32) = (0.5, 2.0);
/// The least and the most the throat is moved, as a ratio: from half as
/// large again to two thirds of it, and as far again.
pub const THROAT: (f32, f32) = (0.5, 2.0);
// How much of the longest period the sound is late by when it is to
// come soon: a grain reaches this far past its middle before the sound
// it needs has come.
const SOON: f64 = 0.75;
// The most grains sounding at once: four at an octave up, and room
// for a period that shortens while long grains are still sounding.
const GRAINS: usize = 12;
// The period taken when there has been no note yet: 5 ms.
const NO_NOTE_HZ: f32 = 200.0;

#[derive(Debug, Clone, Copy, Default)]
struct Grain {
    // When its middle is laid down, where its middle was cut, and
    // half its length, all in samples. Nought long is not sounding.
    mark: f64,
    cut: f64,
    half: f64,
    level: f32,
    // How fast what is in it is read.
    throat: f64,
}

pub struct Shift {
    rate: f32,
    pitch: Pitch,
    late: usize,
    soon: bool,
    heard: Option<PitchRead>,
    buf: Vec<f32>,
    // How many samples have come in.
    now: u64,
    grains: [Grain; GRAINS],
    // When the next grain is to be laid down, where the last was cut,
    // and the period it was cut at.
    next_mark: f64,
    last_cut: f64,
    period: f64,
}

impl Shift {
    /// For notes from `lowest_hz` to `highest_hz` at a host's `rate`.
    /// The lower the lowest, the longer the delay.
    pub fn new(rate: f32, lowest_hz: f32, highest_hz: f32) -> Self {
        let pitch = Pitch::new(rate, lowest_hz, highest_hz);
        let late = pitch.late();
        let longest = (rate / lowest_hz.max(20.0)).ceil() as usize;
        let period = (rate / NO_NOTE_HZ) as f64;
        Self {
            rate,
            pitch,
            late,
            soon: false,
            heard: None,
            buf: vec![0.0; (late + 4 * longest + 64).next_power_of_two()],
            now: 0,
            grains: [Grain::default(); GRAINS],
            next_mark: 0.0,
            last_cut: -(late as f64),
            period,
        }
    }

    /// The same, for playing through: later by three quarters of the
    /// longest period and no more, whatever the note, and following it
    /// by the reading that is soonest (`Pitch::soon`).
    pub fn soon(mut self) -> Self {
        let longest = self.late as f64 / 2.0;
        self.late = (SOON * longest).ceil() as usize;
        self.pitch = self.pitch.soon();
        self.soon = true;
        self.last_cut = -(self.late as f64);
        self
    }

    /// The note it hears, for a plugin to choose the ratio by.
    pub fn heard(&self) -> Option<PitchRead> {
        self.heard
    }

    pub fn reset(&mut self) {
        self.pitch.reset();
        self.heard = None;
        self.buf.fill(0.0);
        self.now = 0;
        self.grains = [Grain::default(); GRAINS];
        (self.next_mark, self.last_cut) = (0.0, -(self.late as f64));
    }

    /// How many samples behind the sound what comes out is, whatever
    /// the ratio: tell the host, and hold back whatever it is mixed
    /// with by as much.
    pub fn late(&self) -> usize {
        self.late
    }

    // The sound as it was at `at`, between samples where need be.
    #[inline]
    fn read(&self, at: f64) -> f32 {
        if at < 0.0 {
            return 0.0;
        }
        let mask = self.buf.len() - 1;
        let whole = at as u64;
        let part = (at - whole as f64) as f32;
        let near = |i: usize| self.buf[(whole as usize).wrapping_add(i).wrapping_sub(1) & mask];
        if part == 0.0 {
            return near(1);
        }
        // A curve through the four round it (Hermite's), and not a line
        // between two, which dulls the top.
        let (a, b, c, d) = (near(0), near(1), near(2), near(3));
        let slope = 0.5 * (c - a);
        let bend = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let twist = 0.5 * (d - a) + 1.5 * (b - c);
        ((twist * part + bend) * part + slope) * part + b
    }

    // Where the pulse near `even` will be, by the last one: the sound
    // round it has not all come yet, so it is not looked for past what
    // has.
    fn expected(&self, even: f64, period: f64) -> f64 {
        let steps = ((even - self.last_cut) / period).round();
        let at = self.last_cut + steps * period;
        let reach = period * 0.125;
        let known = self.now as f64;
        match at + reach <= known {
            true => self.strongest(at, reach),
            false => at,
        }
    }

    // Set right on the pulse of a period that has all come: what the
    // next ones are counted from.
    fn settled(&self, cut: f64, period: f64) -> f64 {
        let back = ((cut + 0.5 * period - self.now as f64) / period)
            .ceil()
            .max(0.0);
        let at = cut - back * period;
        let level = |at: f64| self.read(at).abs();
        let pulse = self.strongest(at, period * 0.5);
        let kept = self.strongest(at, period * 0.125);
        match level(kept) >= 0.7 * level(pulse) {
            true => kept + back * period,
            false => pulse + back * period,
        }
    }

    // The moment the sound is furthest from nought within `reach` of
    // `near`, among what has come in.
    fn strongest(&self, near: f64, reach: f64) -> f64 {
        let from = (near - reach).max(0.0) as u64;
        let to = ((near + reach).max(0.0) as u64).min(self.now);
        let mask = self.buf.len() - 1;
        (from..=to)
            .max_by(|a, b| {
                let level = |i: &u64| self.buf[*i as usize & mask].abs();
                level(a).total_cmp(&level(b))
            })
            .map_or(near, |at| at as f64)
    }

    /// One sample in; one out, `late()` samples on, with its pitch
    /// `ratio` times what it was: 2 is an octave up, 1 is as it was.
    #[inline]
    pub fn next(&mut self, x: f32, ratio: f32) -> f32 {
        self.next_with(x, ratio, 1.0)
    }

    /// The same with the throat moved as well, by a ratio of its own: 1
    /// leaves it, more makes it smaller and brighter and less larger and
    /// darker, and the note is where `ratio` puts it either way.
    #[inline]
    pub fn next_with(&mut self, x: f32, ratio: f32, throat: f32) -> f32 {
        let mask = self.buf.len() - 1;
        self.buf[self.now as usize & mask] = x;
        let read = self.pitch.next(x);
        self.heard = read;
        let n = self.now as f64;
        // A grain reaches a period either side of its mark, so it is
        // begun a period before it.
        if n >= self.next_mark - self.period {
            // With no note there is nothing to move: the grains are
            // laid as they were cut, which is the sound again.
            let (period, ratio, throat) = match read {
                Some(read) => (
                    (self.rate / read.hz) as f64,
                    ratio.clamp(SHIFT.0, SHIFT.1) as f64,
                    throat.clamp(THROAT.0, THROAT.1) as f64,
                ),
                None => (self.period, 1.0, 1.0),
            };
            // Where it would be cut were nothing moved. Asked for no
            // change, that is where it is cut, and the grains are
            // the sound again. Otherwise it is cut a whole number of
            // periods on from the last cut, so each grain starts at
            // the same place in the wave as the last, and then moved
            // onto the strongest moment near there: a voice is a
            // row of pulses, and a grain with its pulse in its
            // middle keeps the throat's shape when it is laid down
            // at a new spacing. One cut off its pulse does not.
            let even = self.next_mark - self.late as f64;
            let cut = if ratio == 1.0 && throat == 1.0 {
                even
            } else if self.soon {
                self.expected(even, period)
            } else {
                // The strongest moment of the period round where it
                // would be cut: the pulse. But where the wave has two
                // moments nearly as strong, hopping between them
                // would roughen it, so the one in step with the last
                // cut is kept while it is within a third of the
                // strongest.
                let level = |at: f64| self.read(at).abs();
                let pulse = self.strongest(even, period * 0.5);
                let steps = ((even - self.last_cut) / period).round();
                let kept = self.strongest(self.last_cut + steps * period, period * 0.125);
                match level(kept) >= 0.7 * level(pulse) && (kept - even).abs() <= period * 0.625 {
                    true => kept,
                    false => pulse,
                }
            };
            if let Some(slot) = self
                .grains
                .iter_mut()
                .min_by(|a, b| (a.mark + a.half).total_cmp(&(b.mark + b.half)))
            {
                *slot = Grain {
                    mark: self.next_mark,
                    cut,
                    // Read faster, a grain as long would reach the
                    // pulses either side and be two notes.
                    half: period / throat.max(1.0),
                    throat,
                    // Closer together they add up to more. Each note of
                    // the sound keeps its strength at one over the
                    // ratio, but there are then fewer or more of them
                    // under the same throat, so the root of it keeps
                    // the whole about as loud.
                    level: (1.0 / ratio.sqrt()) as f32,
                };
            }
            let counted = match self.soon && read.is_some() {
                true => self.settled(cut, period),
                false => cut,
            };
            (self.last_cut, self.period) = (counted, period);
            self.next_mark += period / ratio;
        }
        let mut out = 0.0;
        for grain in &self.grains {
            let from_mark = n - grain.mark;
            if grain.half > 0.0 && from_mark.abs() < grain.half {
                let window = 0.5 * (1.0 + (std::f64::consts::PI * from_mark / grain.half).cos());
                out +=
                    self.read(grain.cut + from_mark * grain.throat) * window as f32 * grain.level;
            }
        }
        self.now += 1;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const RATE: f32 = 48_000.0;

    // A voice: a row of pulses, its harmonics falling off, with a bump
    // near 1 kHz as a throat would give, whatever the note.
    fn voice(hz: f32, rate: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| {
                let t = i as f32 / rate;
                (1..=10)
                    .filter(|&k| hz * (k as f32) < rate / 2.0)
                    .map(|k| {
                        let at = hz * k as f32;
                        let throat = 1.0 + 2.0 * (-((at - 1000.0) / 300.0).powi(2)).exp();
                        (TAU * at * t).cos() * 0.15 * throat / k as f32
                    })
                    .sum()
            })
            .collect()
    }

    fn moved(sound: &[f32], rate: f32, ratio: f32) -> Vec<f32> {
        let mut shift = Shift::new(rate, 70.0, 1100.0);
        sound.iter().map(|x| shift.next(*x, ratio)).collect()
    }

    // The note a sound settles on, by the kit's own follower.
    fn note_of(sound: &[f32], rate: f32) -> f32 {
        let mut pitch = Pitch::new(rate, 40.0, 2200.0);
        let reads: Vec<f32> = sound
            .iter()
            .filter_map(|x| pitch.next(*x))
            .map(|read| read.hz)
            .collect();
        let tail = &reads[reads.len() / 2..];
        tail.iter().sum::<f32>() / tail.len() as f32
    }

    fn cents(hz: f32, want: f32) -> f32 {
        1200.0 * (hz / want).log2()
    }

    fn loud(sound: &[f32]) -> f32 {
        (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
    }

    #[test]
    fn a_note_comes_out_at_the_ratio_asked_at_every_rate() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for hz in [110.0, 220.0, 440.0] {
                for ratio in [0.5, 0.75, 0.9439, 1.0595, 1.5, 2.0] {
                    let out = moved(&voice(hz, rate, rate as usize), rate, ratio);
                    let got = note_of(&out[rate as usize / 4..], rate);
                    let off = cents(got, hz * ratio);
                    assert!(
                        off.abs() < 10.0,
                        "{hz} Hz by {ratio} at {rate}: {got} Hz, {off} cents"
                    );
                }
            }
        }
    }

    #[test]
    fn asked_for_no_change_it_is_the_sound_again_a_little_later() {
        // A note, and noise, which has no note: both come back as
        // they went in, to 60 dB, `late()` samples on.
        let mut seed = 0x1234_5678_u32;
        let noise: Vec<f32> = (0..RATE as usize)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                ((seed >> 8) as f32 / (1 << 23) as f32 - 1.0) * 0.3
            })
            .collect();
        for (name, sound) in [
            ("a voice", voice(196.0, RATE, RATE as usize)),
            ("noise", noise),
        ] {
            let mut shift = Shift::new(RATE, 70.0, 1100.0);
            let late = shift.late();
            let out: Vec<f32> = sound.iter().map(|x| shift.next(*x, 1.0)).collect();
            let from = RATE as usize / 4;
            let off: Vec<f32> = (from..sound.len())
                .map(|i| out[i] - sound[i - late])
                .collect();
            let under = 20.0 * (loud(&off) / loud(&sound[from..])).log10();
            assert!(under < -60.0, "{name}: {under} dB off");
        }
    }

    #[test]
    fn the_throat_stays_where_it_was_while_the_note_moves() {
        // The voice has its bump near 1 kHz. Moved up a fifth, the
        // harmonic nearest 1 kHz is still the strongest there, where a
        // record played faster would have taken the bump to 1.5 kHz.
        let rate = RATE;
        let out = moved(&voice(200.0, rate, rate as usize), rate, 1.5);
        let part = &out[rate as usize / 2..];
        let power = |hz: f32| {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, x) in part.iter().enumerate() {
                let turn = (TAU * hz * i as f32 / rate) as f64;
                re += *x as f64 * turn.cos();
                im += *x as f64 * turn.sin();
            }
            10.0 * (re * re + im * im).log10()
        };
        // Harmonics of 300 Hz: 900 is by the bump, 1500 is not.
        assert!(
            power(900.0) > power(1500.0) + 6.0,
            "900 Hz {} dB, 1500 Hz {} dB",
            power(900.0),
            power(1500.0)
        );
    }

    #[test]
    fn it_comes_out_about_as_loud_as_it_went_in() {
        let sound = voice(220.0, RATE, RATE as usize);
        for ratio in [0.5, 0.8, 1.25, 2.0] {
            let out = moved(&sound, RATE, ratio);
            let change = 20.0 * (loud(&out[12_000..]) / loud(&sound[12_000..])).log10();
            assert!(change.abs() < 3.0, "by {ratio}: {change} dB");
        }
    }

    #[test]
    fn a_ratio_that_glides_is_followed_without_a_click() {
        // An octave down to an octave up over a second: no step from
        // one sample to the next bigger than the sound itself makes.
        let sound = voice(220.0, RATE, RATE as usize);
        let mut shift = Shift::new(RATE, 70.0, 1100.0);
        let out: Vec<f32> = sound
            .iter()
            .enumerate()
            .map(|(i, x)| shift.next(*x, 0.5 * 4f32.powf(i as f32 / RATE)))
            .collect();
        let step = |s: &[f32]| {
            s.windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max)
        };
        assert!(out.iter().all(|x| x.is_finite()));
        // From a quarter of a second in: the voice's own first sample
        // is a step from silence, and comes out as one.
        let from = RATE as usize / 4;
        assert!(
            step(&out[from..]) < 3.0 * step(&sound),
            "{} against {}",
            step(&out[from..]),
            step(&sound)
        );
    }

    #[test]
    fn silence_is_silence_and_reset_forgets() {
        let mut shift = Shift::new(RATE, 70.0, 1100.0);
        assert!((0..4800).all(|_| shift.next(0.0, 1.5) == 0.0));
        voice(220.0, RATE, 9600).iter().for_each(|x| {
            shift.next(*x, 1.5);
        });
        shift.reset();
        assert!((0..4800).all(|_| shift.next(0.0, 1.5) == 0.0));
    }

    // The level at `hz` of the second half of `sound`, in dB.
    fn power(sound: &[f32], hz: f32) -> f64 {
        let part = &sound[sound.len() / 2..];
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, x) in part.iter().enumerate() {
            let turn = (TAU * hz * i as f32 / RATE) as f64;
            re += *x as f64 * turn.cos();
            im += *x as f64 * turn.sin();
        }
        10.0 * (re * re + im * im).log10()
    }

    #[test]
    fn the_throat_moves_by_itself_and_the_note_stays() {
        // Its bump is near 1 kHz: smaller by a half it is near 1.5 kHz,
        // larger by as much near 670 Hz, the note where it was.
        let sound = voice(200.0, RATE, RATE as usize);
        for (throat, over, under) in [(1.5, 1600.0, 1000.0), (0.667, 600.0, 1200.0)] {
            for soon in [false, true] {
                let mut shift = Shift::new(RATE, 70.0, 1100.0);
                if soon {
                    shift = shift.soon();
                }
                let out: Vec<f32> = sound
                    .iter()
                    .map(|x| shift.next_with(*x, 1.0, throat))
                    .collect();
                let off = cents(note_of(&out[RATE as usize / 4..], RATE), 200.0);
                assert!(off.abs() < 10.0, "throat {throat}: {off} cents");
                let (was, is) = (
                    power(&sound, over) - power(&sound, under),
                    power(&out, over) - power(&out, under),
                );
                assert!(
                    is > was + 6.0,
                    "throat {throat}, soon {soon}: {is} from {was}"
                );
            }
        }
    }

    #[test]
    fn for_playing_through_it_is_a_few_milliseconds_late_and_as_true() {
        for (lowest, ms) in [(70.0, 11.0), (165.0, 4.7)] {
            let late = Shift::new(RATE, lowest, 1100.0).soon().late();
            assert!(late as f32 <= ms * RATE / 1000.0, "{lowest} Hz: {late}");
        }
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for hz in [82.4, 110.0, 220.0, 440.0] {
                for ratio in [0.5, 0.75, 0.9439, 1.0595, 1.5, 2.0] {
                    let mut shift = Shift::new(rate, 70.0, 1100.0).soon();
                    let out: Vec<f32> = voice(hz, rate, rate as usize)
                        .iter()
                        .map(|x| shift.next(*x, ratio))
                        .collect();
                    let off = cents(note_of(&out[rate as usize / 4..], rate), hz * ratio);
                    assert!(
                        off.abs() < 10.0,
                        "{hz} Hz by {ratio} at {rate}: {off} cents"
                    );
                }
            }
        }
    }

    #[test]
    fn for_playing_through_no_change_is_still_the_sound_again() {
        let sound = voice(196.0, RATE, RATE as usize);
        let mut shift = Shift::new(RATE, 70.0, 1100.0).soon();
        let late = shift.late();
        let out: Vec<f32> = sound.iter().map(|x| shift.next(*x, 1.0)).collect();
        let from = RATE as usize / 4;
        let off: Vec<f32> = (from..sound.len())
            .map(|i| out[i] - sound[i - late])
            .collect();
        let under = 20.0 * (loud(&off) / loud(&sound[from..])).log10();
        assert!(under < -60.0, "{under} dB off");
    }

    #[test]
    fn for_playing_through_it_keeps_the_throat_and_adds_no_roughness() {
        // What is not on the moved note's own harmonics, against what
        // is: a grain laid off its pulse puts sound between them.
        let sound = voice(200.0, RATE, RATE as usize);
        for soon in [false, true] {
            let mut shift = Shift::new(RATE, 70.0, 1100.0);
            if soon {
                shift = shift.soon();
            }
            let out: Vec<f32> = sound.iter().map(|x| shift.next(*x, 1.5)).collect();
            assert!(
                power(&out, 900.0) > power(&out, 1500.0) + 6.0,
                "soon {soon}"
            );
            for hz in [450.0, 750.0, 1050.0] {
                let between = power(&out, hz) - power(&out, 300.0);
                assert!(between < -40.0, "soon {soon}, {hz} Hz: {between} dB");
            }
        }
    }

    #[test]
    fn a_very_high_sound_keeps_its_top_when_the_note_is_moved() {
        // Its 40th harmonic, near 10 kHz: read between samples along a
        // line it would lose a decibel and more.
        let hz = 250.0;
        let sound: Vec<f32> = (0..RATE as usize)
            .map(|i| {
                let at = |k: f32| (TAU * hz * k * i as f32 / RATE).cos();
                0.3 * at(1.0) + 0.1 * at(39.0) + 0.1 * at(40.0) + 0.1 * at(41.0)
            })
            .collect();
        // How sharply it bends, which at these pitches is all top.
        let top = |s: &[f32]| {
            let bends: Vec<f32> = s[s.len() / 2..]
                .windows(3)
                .map(|w| w[0] - 2.0 * w[1] + w[2])
                .collect();
            loud(&bends)
        };
        let change = 20.0 * (top(&moved(&sound, RATE, 1.0595)) / top(&sound)).log10();
        assert!(change.abs() < 0.5, "{change} dB");
    }

    #[test]
    fn the_note_it_hears_is_given_for_a_ratio_to_be_chosen_by() {
        // Pulled to 220 Hz from a little under it, by what it hears.
        let sound = voice(208.0, RATE, RATE as usize);
        let mut shift = Shift::new(RATE, 70.0, 1100.0).soon();
        let out: Vec<f32> = sound
            .iter()
            .map(|x| {
                let ratio = shift.heard().map_or(1.0, |read| 220.0 / read.hz);
                shift.next(*x, ratio)
            })
            .collect();
        let off = cents(note_of(&out[RATE as usize / 4..], RATE), 220.0);
        assert!(off.abs() < 10.0, "{off} cents");
        shift.reset();
        assert_eq!(shift.heard(), None);
    }

    // What moving a note costs: `DAP_MEASURE=1 cargo test --release -p
    // kit-dsp what_moving_costs -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_moving_costs() {
        let sound = voice(110.0, RATE, RATE as usize * 10);
        for soon in [false, true] {
            let mut shift = Shift::new(RATE, 70.0, 1100.0);
            if soon {
                shift = shift.soon();
            }
            let at = std::time::Instant::now();
            for x in &sound {
                std::hint::black_box(shift.next_with(*x, 1.26, 1.1));
            }
            let share = at.elapsed().as_secs_f64() * 10.0;
            println!("moving, soon {soon}: {share:.2}% of a core");
        }
    }
}
