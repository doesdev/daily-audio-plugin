//! What an instance sounds like, at a glance: how loud it is at each
//! of a few pitches, going in and coming out, for the small picture
//! another draws of it in its list (`crate::others`).
//!
//! Read from the last moments the scope keeps anyway, off the audio
//! thread, and only while somebody looks: one short transform of both
//! at once, some ten times a second. It is as coarse as a picture the
//! size of a thumb can show. What an editor draws behind an equaliser's
//! curve is far finer and is read elsewhere.

use crate::{SCOPE, Scope};
use kit_dsp::Fft;

/// How many pitches it is read at, a third of an octave apart, and the
/// lowest of them.
pub const STEPS: usize = 30;
pub const LOWEST_HZ: f64 = 25.0;
/// What a pitch with nothing at it reads, in dB.
pub const NOTHING: f64 = -96.0;

const A_THIRD: f64 = 1.259_921_049_894_873;
// How far each may fall from one reading to the next, in dB, so that a
// hit can be seen to have been.
const FALLS: f64 = 4.0;

#[derive(Default)]
pub(crate) struct Glance {
    fft: Option<(Fft, Vec<f64>)>,
    read: Vec<f64>,
    at: u64,
}

impl Glance {
    /// How loud it is at each pitch in whole dB, going in and after
    /// that coming out, a full sine reading nought. `None` until there
    /// has been a moment of sound.
    pub fn read(&mut self, scope: &Scope) -> Option<Vec<f64>> {
        let written = scope.written();
        if written < SCOPE as u64 {
            return None;
        }
        let still = std::mem::replace(&mut self.at, written) == written;
        // Nothing has been played since: what was heard dies away.
        let now = match still {
            true => vec![NOTHING; 2 * STEPS],
            false => self.now(scope),
        };
        if self.read.is_empty() {
            self.read = vec![NOTHING; 2 * STEPS];
        }
        for (was, now) in self.read.iter_mut().zip(now) {
            *was = now.max(*was - FALLS).max(NOTHING);
        }
        Some(self.read.iter().map(|db| db.round()).collect())
    }

    fn now(&mut self, scope: &Scope) -> Vec<f64> {
        let (fft, window) = self.fft.get_or_insert_with(|| {
            let turn = std::f64::consts::TAU / SCOPE as f64;
            let window = (0..SCOPE).map(|i| 0.5 - 0.5 * (turn * i as f64).cos());
            (Fft::new(SCOPE), window.collect())
        });
        let (mut came, mut went) = (Vec::new(), Vec::new());
        scope.latest(SCOPE, &mut came, &mut went);
        // One is the real half and the other the imaginary: they come
        // apart again by how each half of the turn mirrors the other.
        let windowed = |x: &[f32]| x.iter().zip(&*window).map(|(x, w)| *x as f64 * w).collect();
        let (mut re, mut im): (Vec<f64>, Vec<f64>) = (windowed(&came), windowed(&went));
        fft.run(&mut re, &mut im, false);
        let power = |k: usize| {
            let m = (SCOPE - k) % SCOPE;
            let half = |a: f64, b: f64| (a * a + b * b) / 4.0;
            [
                half(re[k] + re[m], im[k] - im[m]),
                half(im[k] + im[m], re[k] - re[m]),
            ]
        };
        // A full sine is a quarter of the length at its peak, and half
        // as much power again is in the two beside it.
        let full = (SCOPE as f64 / 4.0).powi(2) * 1.5;
        let bin = scope.rate().max(1.0) as f64 / SCOPE as f64;
        let mut out = vec![NOTHING; 2 * STEPS];
        for step in 0..STEPS {
            let hz = LOWEST_HZ * A_THIRD.powi(step as i32);
            let edge = |by: f64| (hz * by / bin).round() as usize;
            let (from, to) = (edge(A_THIRD.powf(-0.5)), edge(A_THIRD.sqrt()));
            // Narrower than the transform can tell, low down: the
            // nearest there is.
            let (from, to) = (from.max(1), to.max(from.max(1) + 1).min(SCOPE / 2));
            let sums = (from..to)
                .map(power)
                .fold([0.0; 2], |sum, one| [sum[0] + one[0], sum[1] + one[1]]);
            for (way, sum) in sums.into_iter().enumerate() {
                out[way * STEPS + step] = (10.0 * (sum / full).max(1e-12).log10()).max(NOTHING);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_of(hz: f64) -> usize {
        ((hz / LOWEST_HZ).ln() / A_THIRD.ln()).round() as usize
    }

    fn play(scope: &Scope, rate: f64, came: (f64, f64), went: (f64, f64)) {
        let at = |(hz, level): (f64, f64), i: usize| {
            (level * (std::f64::consts::TAU * hz * i as f64 / rate).sin()) as f32
        };
        for i in 0..SCOPE {
            scope.push(at(came, i), at(went, i), 0.0);
        }
    }

    #[test]
    fn a_tone_is_seen_at_its_pitch_and_level_going_in_and_coming_out() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let scope = Scope::default();
            scope.set_rate(rate as f32);
            let mut glance = Glance::default();
            assert_eq!(glance.read(&scope), None, "nothing played yet");
            play(&scope, rate, (1000.0, 1.0), (4000.0, 0.1));
            let read = glance.read(&scope).expect("a reading");
            let (came, went) = read.split_at(STEPS);
            assert!((came[step_of(1000.0)]).abs() <= 1.0, "{rate}: {came:?}");
            assert!(
                (went[step_of(4000.0)] + 20.0).abs() <= 1.0,
                "{rate}: {went:?}"
            );
            // Neither is seen in the other's.
            assert!(came[step_of(4000.0)] < -80.0, "{rate}: {came:?}");
            assert!(went[step_of(1000.0)] < -80.0, "{rate}: {went:?}");
        }
    }

    #[test]
    fn one_that_plays_no_more_dies_away_to_nothing() {
        let scope = Scope::default();
        scope.set_rate(48_000.0);
        let mut glance = Glance::default();
        play(&scope, 48_000.0, (1000.0, 1.0), (1000.0, 1.0));
        let first = glance.read(&scope).unwrap()[step_of(1000.0)];
        let next = glance.read(&scope).unwrap()[step_of(1000.0)];
        assert!(next < first && next > first - 6.0, "{first} then {next}");
        (0..30).for_each(|_| drop(glance.read(&scope)));
        assert!(glance.read(&scope).unwrap().iter().all(|db| *db == NOTHING));
    }
}
