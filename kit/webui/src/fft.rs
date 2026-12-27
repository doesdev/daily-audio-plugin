//! The transform the pictures of pitch are worked out with: in place,
//! in single numbers, whatever power of two long. Off the audio
//! thread, where a picture is made.

pub(crate) struct Fft {
    size: usize,
    // The turns of each doubling one after the other, so that a run of
    // them is read in order: 1 for the first, 2 for the next, and on.
    cos: Vec<f32>,
    sin: Vec<f32>,
}

impl Fft {
    pub fn new(size: usize) -> Self {
        let halves = || (0..size.trailing_zeros()).map(|bit| 1usize << bit);
        let turns = || {
            halves().flat_map(|half| {
                (0..half).map(move |k| std::f64::consts::PI * k as f64 / half as f64)
            })
        };
        Self {
            size,
            cos: turns().map(|turn| turn.cos() as f32).collect(),
            sin: turns().map(|turn| -turn.sin() as f32).collect(),
        }
    }

    /// Where the sample at `k` is put before `run`.
    #[inline]
    pub fn place(&self, k: usize) -> usize {
        k.reverse_bits() >> (usize::BITS - self.size.trailing_zeros())
    }

    /// The transform of what `place` has laid out in `re` and `im`.
    pub fn run(&self, re: &mut [f32], im: &mut [f32]) {
        let mut half = 1;
        while half < self.size {
            let (cos, sin) = (&self.cos[half - 1..], &self.sin[half - 1..]);
            let pairs = re
                .chunks_exact_mut(2 * half)
                .zip(im.chunks_exact_mut(2 * half));
            for (re, im) in pairs {
                let (re_a, re_b) = re.split_at_mut(half);
                let (im_a, im_b) = im.split_at_mut(half);
                let first = re_a.iter_mut().zip(im_a);
                let second = re_b.iter_mut().zip(im_b);
                let turns = cos.iter().zip(sin);
                for (((ar, ai), (br, bi)), (cos, sin)) in first.zip(second).zip(turns) {
                    let x = *br * cos - *bi * sin;
                    let y = *br * sin + *bi * cos;
                    (*br, *bi) = (*ar - x, *ai - y);
                    (*ar, *ai) = (*ar + x, *ai + y);
                }
            }
            half *= 2;
        }
    }
}
