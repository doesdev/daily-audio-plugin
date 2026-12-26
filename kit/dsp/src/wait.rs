//! A sound made to wait a fixed number of samples: what the sound as it
//! came in does while an effect that looks ahead makes its own, so the
//! two can be mixed, matched or taken from each other. For a wait that
//! moves, or that falls between samples, there is `Delay`.

#[derive(Debug, Clone)]
pub struct Wait {
    ring: Vec<f32>,
    at: usize,
}

impl Wait {
    /// A wait of `late` samples, silent until they have gone by.
    /// Allocates.
    pub fn new(late: usize) -> Self {
        Self {
            ring: vec![0.0; late],
            at: 0,
        }
    }

    /// Takes `x` in and gives back what went in as long ago as this is
    /// long: `x` itself where that is no time at all. Wrapped by a
    /// compare, which costs a great deal less than a remainder at
    /// every sample.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        if self.ring.is_empty() {
            return x;
        }
        let out = std::mem::replace(&mut self.ring[self.at], x);
        self.at = if self.at + 1 == self.ring.len() {
            0
        } else {
            self.at + 1
        };
        out
    }

    pub fn reset(&mut self) {
        self.ring.fill(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_in_comes_out_that_many_samples_later() {
        for late in [0usize, 1, 2, 7, 64] {
            let mut wait = Wait::new(late);
            let out: Vec<f32> = (1..=200).map(|i| wait.next(i as f32)).collect();
            for (i, v) in out.iter().enumerate() {
                let want = (i + 1).saturating_sub(late) as f32;
                assert_eq!(*v, want, "{late} late, at {i}");
            }
            wait.reset();
            let after: Vec<f32> = (0..late).map(|_| wait.next(1.0)).collect();
            assert!(after.iter().all(|v| *v == 0.0), "{late} late, forgotten");
        }
    }
}
