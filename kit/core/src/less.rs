//! A sound less the one it was made from: what was done to it, for
//! someone to hear.

// How long it takes to be heard, and to be gone.
const FADE_SECONDS: f32 = 0.01;
// How far back it is looked for how much of the one is in the other.
const BACK_SECONDS: f32 = 0.4;
// The most a sound is turned up to be as loud as what became of it.
const MOST: f64 = 16.0;

/// How a change is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wants {
    /// What goes out less what came in, as they are.
    AsItIs,
    /// The same once what came in is turned to where the least is left:
    /// a change of level alone leaves nothing, and does not drown the
    /// rest.
    AsLoud,
}

/// Takes what came in away from what goes out for as long as it is
/// wanted, and fades between the two. Allocates nothing.
#[derive(Debug, Clone)]
pub struct Less {
    step: f32,
    rate: f32,
    // How much of what came in is taken away, and how loud it is then.
    share: f32,
    gain: f32,
    was: Wants,
    // What the two have in common lately, and what came in.
    both: f64,
    came: f64,
}

impl Less {
    pub fn new(rate: f32) -> Self {
        Self {
            step: 1.0 / (FADE_SECONDS * rate).max(1.0),
            rate,
            share: 0.0,
            gain: 1.0,
            was: Wants::AsItIs,
            both: 0.0,
            came: 0.0,
        }
    }

    /// Whole again at once: for a render, which is never less.
    pub fn stop(&mut self) {
        self.share = 0.0;
    }

    /// Whether any of it is being taken away, or still fading.
    pub fn is_on(&self) -> bool {
        self.share > 0.0
    }

    /// The first `n` of `outs` less `ins`, which are as late. One
    /// channel in stands for every one out.
    pub fn take<I, O>(&mut self, n: usize, wants: Option<Wants>, ins: &[I], outs: &mut [O])
    where
        I: AsRef<[f32]>,
        O: AsRef<[f32]> + AsMut<[f32]>,
    {
        if wants.is_none() && self.share == 0.0 {
            return;
        }
        let starts = self.share == 0.0;
        self.was = wants.unwrap_or(self.was);
        let gain_to = match self.was {
            Wants::AsItIs => 1.0,
            Wants::AsLoud => self.found(n, starts, ins, outs),
        };
        if starts {
            self.gain = gain_to;
        }
        let (from, gain_from, step) = (self.share, self.gain, self.step);
        let next = |share: f32| match wants.is_some() {
            true => (share + step).min(1.0),
            false => (share - step).max(0.0),
        };
        let turned = |gain: f32| gain + (gain_to - gain).clamp(-step, step);
        for (ch, out) in outs.iter_mut().enumerate() {
            let Some(came) = ins.get(ch).or(ins.last()) else {
                return;
            };
            let (mut share, mut gain) = (from, gain_from);
            for (y, x) in out.as_mut()[..n].iter_mut().zip(came.as_ref()) {
                (share, gain) = (next(share), turned(gain));
                *y -= x * share * gain;
            }
        }
        self.gain = (0..n).fold(gain_from, |gain, _| turned(gain));
        self.share = (0..n).fold(from, |share, _| next(share));
    }

    // How loud what came in has to be for the least of what goes out to
    // be left without it, over the last of the sound.
    fn found<I, O>(&mut self, n: usize, starts: bool, ins: &[I], outs: &[O]) -> f32
    where
        I: AsRef<[f32]>,
        O: AsRef<[f32]>,
    {
        let stays = match starts {
            true => 0.0,
            false => (-(n as f64) / (BACK_SECONDS * self.rate) as f64).exp(),
        };
        (self.both, self.came) = (self.both * stays, self.came * stays);
        for (ch, out) in outs.iter().enumerate() {
            let came = ins.get(ch).or(ins.last()).map_or(&[][..], AsRef::as_ref);
            for (y, x) in out.as_ref()[..n].iter().zip(came) {
                self.both += *y as f64 * *x as f64;
                self.came += *x as f64 * *x as f64;
            }
        }
        // What is no number would be kept for good.
        if !(self.both.is_finite() && self.came.is_finite()) {
            (self.both, self.came) = (0.0, 0.0);
        }
        // Silence says nothing of it: it stays where it was.
        match self.came > 1e-12 {
            true => (self.both / self.came).clamp(0.0, MOST) as f32,
            false => self.gain,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const N: usize = 64;

    fn tone(hz: f32, much: f32) -> Vec<f32> {
        let turn = std::f32::consts::TAU * hz / RATE;
        (0..48_000)
            .map(|i| (i as f32 * turn).sin() * much)
            .collect()
    }

    // What is heard of `went` less `came`, a block at a time, with what
    // is wanted from each half of it.
    fn heard(came: &[f32], went: &[f32], wants: [Option<Wants>; 2]) -> Vec<f32> {
        let mut less = Less::new(RATE);
        let mut out = went.to_vec();
        for at in (0..out.len()).step_by(N) {
            let wants = wants[usize::from(at >= out.len() / 2)];
            let ins = [&came[at..at + N]];
            less.take(N, wants, &ins, &mut [&mut out[at..at + N]]);
        }
        out
    }

    fn peak(of: &[f32]) -> f32 {
        of.iter().fold(0.0, |most, x| most.max(x.abs()))
    }

    fn made(came: &[f32], much: f32, added: &[f32]) -> Vec<f32> {
        came.iter().zip(added).map(|(x, y)| x * much + y).collect()
    }

    #[test]
    fn once_as_loud_only_what_is_not_a_change_of_level_is_left() {
        let came = tone(200.0, 0.4);
        let none = vec![0.0; came.len()];
        let added = tone(3000.0, 0.01);
        for much in [0.5, 1.0, 3.0] {
            // As they are, the level alone drowns what was added.
            let went = made(&came, much, &added);
            let plain = heard(&came, &went, [Some(Wants::AsItIs); 2]);
            assert!(peak(&plain[24_000..]) >= (much - 1.0f32).abs() * 0.39);
            let left = heard(&came, &went, [Some(Wants::AsLoud); 2]);
            for (i, (x, want)) in left.iter().zip(&added).enumerate().skip(24_000) {
                assert!((x - want).abs() < 1e-3, "{much} at {i}: {x} and not {want}");
            }
            let went = made(&came, much, &none);
            let left = heard(&came, &went, [Some(Wants::AsLoud); 2]);
            assert!(peak(&left[24_000..]) < 1e-4, "{much}");
        }
    }

    #[test]
    fn it_comes_and_goes_with_no_jump_and_leaves_the_sound_as_it_was() {
        let came = tone(100.0, 0.5);
        let went = made(&came, 2.0, &vec![0.0; came.len()]);
        for wants in [
            [None, Some(Wants::AsItIs)],
            [None, Some(Wants::AsLoud)],
            [Some(Wants::AsLoud), None],
            [Some(Wants::AsItIs), Some(Wants::AsLoud)],
            [Some(Wants::AsLoud), Some(Wants::AsItIs)],
        ] {
            let out = heard(&came, &went, wants);
            // The tone itself moves by 0.013 at the most, and a fade
            // over ten thousandths of a second by 0.003.
            let jump = out.windows(2).map(|w| (w[1] - w[0]).abs());
            let jump = jump.fold(0.0, f32::max);
            assert!(jump < 0.02, "{wants:?}: {jump}");
            if wants[1].is_none() {
                assert_eq!(out[25_000..], went[25_000..]);
            }
        }
        assert_eq!(heard(&came, &went, [None; 2]), went);
    }

    #[test]
    fn what_was_left_out_or_turned_over_is_all_change() {
        let came = tone(200.0, 0.4);
        let other = tone(3000.0, 0.2);
        // Nothing of what came in is in it: the whole of it is heard.
        let left = heard(&came, &other, [Some(Wants::AsLoud); 2]);
        for (x, want) in left.iter().zip(&other).skip(24_000) {
            assert!((x - want).abs() < 1e-3, "{x} and not {want}");
        }
        // Upside down is a change, and not a level under nothing.
        let over: Vec<f32> = came.iter().map(|x| -x).collect();
        let left = heard(&came, &over, [Some(Wants::AsLoud); 2]);
        assert!(peak(&left[24_000..]) > 0.39);
        // And silence is no reason to lose the level that was found.
        let mut less = Less::new(RATE);
        let quiet = [0.0f32; N];
        less.take(
            N,
            Some(Wants::AsLoud),
            &[&came[..N]],
            &mut [&mut came[..N].to_vec()],
        );
        less.take(
            N,
            Some(Wants::AsLoud),
            &[&quiet],
            &mut [&mut quiet.to_vec()],
        );
        assert_eq!(less.gain, 1.0);
        less.take(N, Some(Wants::AsLoud), &[&quiet], &mut [&mut [f32::NAN; N]]);
        less.take(
            N,
            Some(Wants::AsLoud),
            &[&came[..N]],
            &mut [&mut came[..N].to_vec()],
        );
        assert!((less.gain - 1.0).abs() < 1e-6, "{}", less.gain);
    }
}
