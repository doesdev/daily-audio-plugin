//! Sound at one sample rate read at another, at any point between two
//! of its samples (`send`): one table of a windowed sinc, made once,
//! that serves every pair of rates. Reading allocates nothing.

/// How many of the slower rate's samples it looks either side of a
/// point.
const REACH: usize = 32;
// Points in the table for each of those, read between in a line: what
// that is off by is a hundred decibels down.
const FINE: usize = 512;
// The window's shape: what it leaves over is 90 dB down.
const BETA: f64 = 9.0;

pub(crate) struct Recast {
    table: Box<[f32]>,
}

// The one of its kind a Kaiser window is made of.
fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..60 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

/// How many samples either side of a point are read when it is read
/// `step` of them at a time.
pub(crate) fn reach(step: f64) -> u64 {
    (REACH as f64 * step.max(1.0)).ceil() as u64
}

impl Recast {
    pub fn new() -> Self {
        let table = (0..REACH * FINE + 2).map(|k| {
            let at = k as f64 / FINE as f64;
            let turn = std::f64::consts::PI * at;
            let sinc = if k == 0 { 1.0 } else { turn.sin() / turn };
            let across = 1.0 - (at / REACH as f64).powi(2);
            (sinc * bessel(BETA * across.max(0.0).sqrt()) / bessel(BETA)) as f32
        });
        Self {
            table: table.collect(),
        }
    }

    fn weight(&self, at: f64) -> f32 {
        let at = at.abs() * FINE as f64;
        let k = at as usize;
        let on = (at - k as f64) as f32;
        match self.table.get(k..k + 2) {
            Some([a, b]) => a + (b - a) * on,
            _ => 0.0,
        }
    }

    /// The sound at `at`, a count of samples and part of one, when it
    /// is read `step` samples at a time: what is too high for whoever
    /// reads it so is left out. `of` gives the sample at a count.
    pub fn read(&self, at: f64, step: f64, mut of: impl FnMut(u64) -> [f32; 2]) -> [f32; 2] {
        let narrow = 1.0 / step.max(1.0);
        let (here, wide) = (at as u64, reach(step));
        let mut sum = [0.0f32; 2];
        for count in (here + 1).saturating_sub(wide)..=here + wide {
            let weight = self.weight((count as f64 - at) * narrow);
            let [l, r] = of(count);
            sum[0] += l * weight;
            sum[1] += r * weight;
        }
        sum.map(|x| x * narrow as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steady_level_is_read_at_its_level_anywhere() {
        let recast = Recast::new();
        for step in [0.25, 0.5, 0.91875, 1.0884, 2.0, 4.3537] {
            for k in 0..100 {
                let at = 1000.0 + k as f64 * 0.0137;
                let [l, r] = recast.read(at, step, |_| [1.0, -0.5]);
                assert!((l - 1.0).abs() < 1e-4, "step {step} at {at}: {l}");
                assert!((r + 0.5).abs() < 1e-4, "step {step} at {at}: {r}");
            }
        }
    }

    #[test]
    fn on_a_sample_it_is_that_sample() {
        let recast = Recast::new();
        let sound = |count: u64| [(count % 7) as f32, (count % 5) as f32];
        for count in 500..520 {
            let read = recast.read(count as f64, 1.0, sound);
            for (a, b) in read.iter().zip(sound(count)) {
                assert!((a - b).abs() < 1e-4, "{count}: {read:?}");
            }
        }
    }
}
