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
//! This is the plain method and a base on purpose. It takes a ratio
//! and nothing else: what the ratio should be (a scale, a note to pull
//! to, how fast to get there) is the plugin's to decide, as is
//! anything done to the grains themselves. Nothing here allocates
//! after `new`.

use crate::Pitch;

/// The least and the most the pitch is moved, as a ratio: an octave
/// either way.
pub const SHIFT: (f32, f32) = (0.5, 2.0);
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
}

pub struct Shift {
    rate: f32,
    pitch: Pitch,
    late: usize,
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
            buf: vec![0.0; (late + 4 * longest + 64).next_power_of_two()],
            now: 0,
            grains: [Grain::default(); GRAINS],
            next_mark: 0.0,
            last_cut: -(late as f64),
            period,
        }
    }

    pub fn reset(&mut self) {
        self.pitch.reset();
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
        let a = self.buf[whole as usize & mask];
        if part == 0.0 {
            return a;
        }
        a + (self.buf[(whole as usize + 1) & mask] - a) * part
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
        let mask = self.buf.len() - 1;
        self.buf[self.now as usize & mask] = x;
        let read = self.pitch.next(x);
        let n = self.now as f64;
        // A grain reaches a period either side of its mark, so it is
        // begun a period before it.
        if n >= self.next_mark - self.period {
            // With no note there is nothing to move: the grains are
            // laid as they were cut, which is the sound again.
            let (period, ratio) = match read {
                Some(read) => (
                    (self.rate / read.hz) as f64,
                    ratio.clamp(SHIFT.0, SHIFT.1) as f64,
                ),
                None => (self.period, 1.0),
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
            let cut = if ratio == 1.0 {
                even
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
                    half: period,
                    // Closer together they add up to more. Each note of
                    // the sound keeps its strength at one over the
                    // ratio, but there are then fewer or more of them
                    // under the same throat, so the root of it keeps
                    // the whole about as loud.
                    level: (1.0 / ratio.sqrt()) as f32,
                };
            }
            (self.last_cut, self.period) = (cut, period);
            self.next_mark += period / ratio;
        }
        let mut out = 0.0;
        for grain in &self.grains {
            let from_mark = n - grain.mark;
            if grain.half > 0.0 && from_mark.abs() < grain.half {
                let window = 0.5 * (1.0 + (std::f64::consts::PI * from_mark / grain.half).cos());
                out += self.read(grain.cut + from_mark) * window as f32 * grain.level;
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
}
