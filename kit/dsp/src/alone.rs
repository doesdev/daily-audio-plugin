//! One part of the spectrum heard alone, for a while: what an editor
//! asks for to hear what a band holds. It is no part of a plugin's
//! sound. Nothing is late by it, and with nothing asked for what goes
//! through is untouched, to the bit, and costs nothing.
//!
//! Each edge falls 24 dB an octave. From the whole to a part, and from
//! one part to another, it fades, so none is a click.

use crate::Svf;

/// The edges of what is heard, in Hz: nought for no lower edge and
/// infinity for no upper one.
pub type Part = [f32; 2];

const FADE_MS: f32 = 20.0;
const BUTTERWORTH: f32 = std::f32::consts::FRAC_1_SQRT_2;

// The filters of one part, a channel at a time, and how much of what
// goes out is theirs.
struct Way {
    part: Part,
    share: f32,
    edges: Vec<[Svf; 4]>,
}

impl Way {
    fn new(rate: f32, channels: usize) -> Self {
        Self {
            part: [0.0, f32::INFINITY],
            share: 0.0,
            edges: vec![[Svf::new(rate); 4]; channels],
        }
    }

    fn start(&mut self, part: Part) {
        self.part = part;
        for [low, low_too, high, high_too] in &mut self.edges {
            for (edge, hz) in [(low, 0), (low_too, 0), (high, 1), (high_too, 1)] {
                edge.reset();
                if part[hz] > 0.0 && part[hz].is_finite() {
                    edge.set(part[hz], BUTTERWORTH);
                }
            }
        }
    }

    #[inline]
    fn next(&mut self, ch: usize, x: f32) -> f32 {
        let [low, low_too, high, high_too] = &mut self.edges[ch];
        let x = match self.part[0] > 0.0 {
            true => low_too.next(low.next(x).high).high,
            false => x,
        };
        match self.part[1].is_finite() {
            true => high_too.next(high.next(x).low).low,
            false => x,
        }
    }
}

pub struct Alone {
    // Two, so that one part can fade out as the next fades in.
    ways: [Way; 2],
    whole: f32,
    step: f32,
}

impl Alone {
    pub fn new(rate: f32, channels: usize) -> Self {
        Self {
            ways: [Way::new(rate, channels), Way::new(rate, channels)],
            whole: 1.0,
            step: 1000.0 / (FADE_MS * rate),
        }
    }

    /// The whole sound at once, with nothing fading.
    pub fn reset(&mut self) {
        self.whole = 1.0;
        self.ways.iter_mut().for_each(|way| way.share = 0.0);
    }

    /// Takes `outs` to the `part` asked for, or with none to the whole
    /// sound.
    pub fn process(&mut self, part: Option<Part>, outs: &mut [Vec<f32>], frames: usize) {
        if part.is_none() && self.whole == 1.0 {
            // Nothing left of a part by the rounding of its fade.
            self.reset();
            return;
        }
        let of = |ways: &[Way; 2], part| ways.iter().position(|w| w.share > 0.0 && w.part == part);
        let to = part.and_then(|part| {
            of(&self.ways, part).or_else(|| {
                // Another part starts once there is a way free of
                // sound for it: until then the last one goes on.
                let free = self.ways.iter().position(|way| way.share == 0.0)?;
                self.ways[free].start(part);
                Some(free)
            })
        });
        let louder = |k: &usize| self.ways[*k].share > 0.0;
        let to = to.or_else(|| part.and_then(|_| (0..2).rfind(louder)));
        let aims = [to == Some(0), to == Some(1), to.is_none()];
        let step = self.step;
        let toward = move |share: f32, on: bool| match on {
            true => (share + step).min(1.0),
            false => (share - step).max(0.0),
        };
        let (from, whole) = ([self.ways[0].share, self.ways[1].share], self.whole);
        let mut ended = [from[0], from[1], whole];
        for (ch, out) in outs.iter_mut().enumerate() {
            let mut shares = [from[0], from[1], whole];
            for sample in &mut out[..frames] {
                for (share, on) in shares.iter_mut().zip(aims) {
                    *share = toward(*share, on);
                }
                let x = *sample;
                let mut y = x * shares[2];
                for (way, share) in self.ways.iter_mut().zip(shares) {
                    if share > 0.0 {
                        y += way.next(ch, x) * share;
                    }
                }
                *sample = y;
            }
            ended = shares;
        }
        (self.ways[0].share, self.ways[1].share, self.whole) = (ended[0], ended[1], ended[2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn tone(hz: f32, n: usize) -> Vec<f32> {
        let turn = std::f64::consts::TAU * hz as f64 / RATE as f64;
        (0..n).map(|i| (turn * i as f64).sin() as f32).collect()
    }

    // How loud `hz` is after `part` has been asked for a while, in dB.
    fn level(part: Option<Part>, hz: f32) -> f32 {
        let mut alone = Alone::new(RATE, 1);
        let mut outs = [tone(hz, 48_000)];
        alone.process(part, &mut outs, 48_000);
        let mean = outs[0][24_000..].iter().map(|s| s * s).sum::<f32>() / 24_000.0;
        10.0 * (2.0 * mean).max(1e-12).log10()
    }

    #[test]
    fn a_part_heard_alone_is_its_own_and_not_its_neighbours() {
        let up = f32::INFINITY;
        let cases = [
            ([200.0, 2000.0], 632.0, -0.4, 0.1),
            ([200.0, 2000.0], 50.0, -60.0, -46.0),
            ([200.0, 2000.0], 8000.0, -60.0, -46.0),
            ([0.0, 200.0], 30.0, -0.1, 0.1),
            ([0.0, 200.0], 800.0, -60.0, -46.0),
            ([2000.0, up], 12_000.0, -0.3, 0.1),
            ([2000.0, up], 500.0, -60.0, -46.0),
            // An edge is where the two sides of it are as loud.
            ([200.0, up], 200.0, -6.1, -5.9),
            ([0.0, 200.0], 200.0, -6.1, -5.9),
        ];
        for (part, hz, least, most) in cases {
            let got = level(Some(part), hz);
            assert!((least..most).contains(&got), "{part:?} at {hz}: {got}");
        }
    }

    #[test]
    fn with_nothing_asked_for_the_sound_is_left_to_the_bit() {
        let given = tone(300.0, 9600);
        let mut alone = Alone::new(RATE, 2);
        let mut outs = [given.clone(), given.clone()];
        alone.process(None, &mut outs, 9600);
        assert_eq!(outs[0], given);
        // And again once it has been let go and has faded back.
        alone.process(Some([0.0, 200.0]), &mut outs, 4800);
        let mut outs = [given.clone(), given.clone()];
        alone.process(None, &mut outs, 9600);
        assert_eq!(outs[0][1000..], given[1000..]);
        assert_eq!(outs[0], outs[1], "both channels alike");
    }

    #[test]
    fn going_from_one_part_to_another_is_no_click() {
        // Of a low note, a click is all there is over 5 kHz.
        let given = tone(100.0, 48_000);
        let mut alone = Alone::new(RATE, 1);
        let mut out = Vec::new();
        let asked = [
            None,
            Some([0.0, 300.0]),
            Some([80.0, 400.0]),
            Some([90.0, 500.0]),
            None,
            Some([60.0, f32::INFINITY]),
        ];
        for (k, piece) in given.chunks(64).enumerate() {
            // A new one every 5 ms at first, faster than it can fade.
            let which = if k < 200 { k / 4 } else { k / 60 };
            let mut outs = [piece.to_vec()];
            alone.process(asked[which % asked.len()], &mut outs, piece.len());
            out.extend_from_slice(&outs[0]);
        }
        let mut high = [Svf::new(RATE); 2];
        high.iter_mut().for_each(|svf| svf.set(5000.0, BUTTERWORTH));
        let over: Vec<f32> = out
            .iter()
            .map(|x| {
                let once = high[0].next(*x).high;
                high[1].next(once).high.abs()
            })
            .collect();
        let most = over[4800..].iter().fold(0.0f32, |a, x| a.max(*x));
        // The corner where a fade starts, of a wave at its crest, and
        // 40 dB under what a jump would be.
        assert!(most < 0.002, "{most}");
    }

    #[test]
    fn it_is_the_same_in_blocks_of_any_size() {
        let given = tone(440.0, 4800);
        let through = |size: usize| {
            let mut alone = Alone::new(RATE, 1);
            let mut out = Vec::new();
            for piece in given.chunks(size) {
                let mut outs = [piece.to_vec()];
                alone.process(Some([300.0, 900.0]), &mut outs, piece.len());
                out.extend_from_slice(&outs[0]);
            }
            out
        };
        assert_eq!(through(4800), through(37));
    }
}
