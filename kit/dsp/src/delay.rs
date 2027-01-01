//! A delay line read at any distance back, between samples too, so a
//! delay time can be eased or modulated without stepping.

#[derive(Debug, Clone)]
pub struct Delay {
    buf: Vec<f32>,
    at: usize,
}

impl Delay {
    /// Room for up to `max` samples of delay. Allocates.
    pub fn new(max: usize) -> Self {
        Self {
            buf: vec![0.0; max.max(1) + 2],
            at: 0,
        }
    }

    /// The longest delay it can read.
    pub fn max(&self) -> usize {
        self.buf.len() - 2
    }

    pub fn reset(&mut self) {
        self.buf.fill(0.0);
    }

    #[inline]
    pub fn write(&mut self, x: f32) {
        self.buf[self.at] = x;
        // A turn round the ring by comparing and never by dividing: a
        // division takes an older processor as long as all the rest.
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
    }

    /// The sample written `back` samples ago, where 1 is the last one
    /// written; in between, a straight line between its neighbours.
    #[inline]
    pub fn read(&self, back: f32) -> f32 {
        let back = back.clamp(1.0, self.max() as f32);
        let whole = back as usize;
        let part = back - whole as f32;
        let n = self.buf.len();
        let before = |at: usize, by: usize| match at >= by {
            true => at - by,
            false => at + n - by,
        };
        let a = self.buf[before(self.at, whole)];
        let b = self.buf[before(self.at, whole + 1)];
        a + (b - a) * part
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // What it is held to: every sample it was ever given, kept.
    #[test]
    fn it_reads_to_the_bit_what_a_list_of_everything_would_give() {
        for max in [1usize, 2, 3, 7, 64, 129] {
            let mut d = Delay::new(max);
            let mut all = vec![0.0f32; max + 3];
            for i in 0..max * 5 + 7 {
                let x = (i as f32 * 0.731).sin();
                d.write(x);
                all.push(x);
                let last = all.len();
                for step in 0..=4 * max {
                    let back = (1.0 + step as f32 * 0.25).min(max as f32);
                    let whole = back as usize;
                    let (a, b) = (all[last - whole], all[last - whole - 1]);
                    let want = a + (b - a) * (back - whole as f32);
                    assert_eq!(
                        d.read(back).to_bits(),
                        want.to_bits(),
                        "{back} back of {max}, {i} in"
                    );
                }
            }
        }
    }

    #[test]
    fn reads_what_was_written_that_long_ago() {
        let mut d = Delay::new(8);
        for i in 1..=20 {
            d.write(i as f32);
        }
        let cases = [(1.0, 20.0), (2.0, 19.0), (8.0, 13.0), (2.5, 18.5)];

        for (back, want) in cases {
            assert_eq!(d.read(back), want, "{back} back");
        }
        assert_eq!(d.read(0.0), 20.0, "no nearer than the last sample");
        assert_eq!(d.read(99.0), 13.0, "no further than it has room for");
        d.reset();
        assert_eq!(d.read(3.0), 0.0);
    }
}
