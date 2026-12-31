//! A ceiling held one of four ways, as a plugin offers it
//! (`docs/limiter.md`, "On the face"). At Light a gain that looks ahead
//! holds it (`Ceiling`). Past Light what goes over is first held by the
//! least change that holds it (`LeastChange`), at one of its depths,
//! and the ceiling after it then has next to nothing to do, and is what
//! guarantees the hold.
//!
//! The settings that go with it are `kit::held_playing`,
//! `kit::held_follow`, `kit::held_file` and `kit::held_tones`, with
//! `kit::ceiling_ahead` and `kit::ceiling_between`; `kit::held_way`
//! reads which of the four holds it now.

use crate::{Ceiling, Depth, LeastChange, Release};

impl Depth {
    /// The depth at `way` in `kit::HELD_WAYS`, or none for Light, which
    /// is a gain and has none.
    pub const fn of_way(way: usize) -> Option<Self> {
        match way {
            0 => None,
            1 => Some(Self::Fair),
            2 => Some(Self::Fine),
            _ => Some(Self::Pristine),
        }
    }
}

#[derive(Clone)]
pub struct Held {
    least: Option<LeastChange>,
    ceiling: Ceiling,
}

impl Held {
    /// A ceiling at full scale that looks `look_ms` ahead, held by
    /// `depth`, or by a gain for none. `waited` is for a host that
    /// waits for each block, or for a file that is to be what was
    /// played: the work of each frame is then spread over the half
    /// frame after it, half a frame later still, so that no block
    /// carries a frame's worth. The sound is the same to the last bit.
    /// Allocates.
    pub fn new(
        rate: f32,
        look_ms: f32,
        true_peak: bool,
        depth: Option<Depth>,
        waited: bool,
    ) -> Self {
        // Past Light the ceiling keeps the design of the plain rates
        // at any rate.
        let ceiling = match depth {
            Some(_) => Ceiling::finest(rate, look_ms, true_peak),
            None => Ceiling::new(rate, look_ms, true_peak),
        };
        let least = depth.map(|depth| {
            let mut least = match waited {
                true => LeastChange::spread(rate, true_peak),
                false => LeastChange::new(rate, true_peak),
            };
            least.set_depth(depth);
            least
        });
        Self { least, ceiling }
    }

    /// The ceiling, as a gain: 1 is full scale.
    pub fn set_ceiling(&mut self, linear: f32) {
        self.ceiling.set_ceiling(linear);
        if let Some(least) = self.least.as_mut() {
            least.set_ceiling(linear);
        }
    }

    /// Which depth holds it from the next frame on. Between the three
    /// nothing is later or sooner, so this can be moved as it plays;
    /// going to or from Light is a new `Held`.
    pub fn set_depth(&mut self, depth: Option<Depth>) {
        if let (Some(least), Some(depth)) = (self.least.as_mut(), depth) {
            least.set_depth(depth);
        }
    }

    /// Past Light, how many dB less a tone is taken to hide than noise
    /// as loud (`LeastChange::set_tone`).
    pub fn set_tone(&mut self, db: f32) {
        if let Some(least) = self.least.as_mut() {
            least.set_tone(db);
        }
    }

    /// How the ceiling's gain comes back (`Ceiling::set_release`).
    pub fn set_release(&mut self, release: Option<Release>) {
        self.ceiling.set_release(release);
    }

    /// How far the sides are held together (`Ceiling::set_link`). Past
    /// Light the least change is each side's own already, and this is of
    /// what little is left for the ceiling.
    pub fn set_link(&mut self, amount: f32) {
        self.ceiling.set_link(amount);
    }

    /// Whether the ceiling is held by two gains and not one
    /// (`Ceiling::set_two`), and how far the quick one of them holds the
    /// sides together (`Ceiling::set_strikes`). Told before the first
    /// sample or after `reset`, there is nothing to change over from.
    pub fn set_two(&mut self, two: bool, strikes: f32) {
        self.ceiling.set_two(two);
        self.ceiling.set_strikes(strikes);
    }

    /// How late what comes out is, in samples.
    pub fn delay(&self) -> usize {
        self.least.as_ref().map_or(0, LeastChange::delay) + self.ceiling.delay()
    }

    /// The ceiling's own gain on what last came out: 1 is none. Past
    /// Light the most of what was over has gone before it.
    pub fn gain(&self) -> f32 {
        self.ceiling.gain()
    }

    pub fn reset(&mut self) {
        self.ceiling.reset();
        if let Some(least) = self.least.as_mut() {
            least.reset();
        }
    }

    /// One sample of each side in, and one of each out, `delay()`
    /// samples late and never over the ceiling.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (left, right) = match self.least.as_mut() {
            Some(least) => least.next(left, right),
            None => (left, right),
        };
        self.ceiling.next(left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // A low drum 6 dB over full scale with a quiet tone on it.
    fn drum(n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                let beat = (t * 4.0).fract() / 4.0;
                let turn = |hz: f64, t: f64| (std::f64::consts::TAU * hz * t).sin();
                (2.0 * turn(55.0, beat) * (-beat * 5.0).exp() + 0.05 * turn(5000.0, t)) as f32
            })
            .collect()
    }

    // Light is the ceiling alone and the rest are the least change into
    // it, to the last bit: nothing of its own is added.
    #[test]
    fn each_way_is_the_kits_own_parts_in_a_row_to_the_last_bit() {
        let x = drum(RATE as usize);
        for way in 0..4 {
            let depth = Depth::of_way(way);
            let mut held = Held::new(RATE, 3.0, true, depth, true);
            held.set_ceiling(0.9);
            held.set_tone(18.0);
            let mut ceiling = match depth {
                None => Ceiling::new(RATE, 3.0, true),
                Some(_) => Ceiling::finest(RATE, 3.0, true),
            };
            ceiling.set_ceiling(0.9);
            let mut least = depth.map(|depth| {
                let mut least = LeastChange::spread(RATE, true);
                least.set_ceiling(0.9);
                least.set_tone(18.0);
                least.set_depth(depth);
                least
            });
            for (i, v) in x.iter().enumerate() {
                if i == x.len() / 2 {
                    held.set_two(true, 0.3);
                    ceiling.set_two(true);
                    ceiling.set_strikes(0.3);
                }
                let (l, r) = least.as_mut().map_or((*v, *v), |least| least.next(*v, *v));
                assert_eq!(held.next(*v, *v), ceiling.next(l, r), "way {way}, at {i}");
            }
        }
    }

    // Spread or not, the sound is one and only its lateness differs.
    #[test]
    fn made_for_a_host_that_waits_it_is_the_same_sound_half_a_frame_later() {
        let x = drum(RATE as usize);
        let run = |waited: bool| {
            let mut held = Held::new(RATE, 3.0, true, Some(Depth::Fair), waited);
            let out: Vec<f32> = x.iter().map(|v| held.next(*v, *v).0).collect();
            (held.delay(), out)
        };
        let ((soon, a), (late, b)) = (run(false), run(true));
        assert_eq!(late, soon + 512);
        assert!(a.iter().zip(&b[512..]).all(|(a, b)| a == b));
    }
}
