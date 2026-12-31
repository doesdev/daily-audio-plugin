//! How loud what is heard alone is played: a narrow window on a quiet pitch
//! is far under the song it is from. It is the editor's and never a
//! setting, so it is not saved and a render has none of it.

// How long it takes to get there, and to let go of a peak held down.
const EASE_SECONDS: f32 = 0.02;
const HOLD_SECONDS: f32 = 0.15;
/// The most it is turned up or down, in dB.
pub const HEARS_DB: f32 = 24.0;

// Where it stands in what an editor asks to hear (`Scope::hear`): whole dB
// in the top eight bits, so nothing there is as it was.
const AT: u32 = 24;

/// The part of what an editor asks to hear that says how loud, for `db`.
pub fn hears_db(db: f32) -> u32 {
    let whole = db.clamp(-HEARS_DB, HEARS_DB).round() as i8;
    (whole as u8 as u32) << AT
}

pub(crate) fn asked_db(hearing: u32) -> f32 {
    ((hearing >> AT) as u8 as i8 as f32).clamp(-HEARS_DB, HEARS_DB)
}

/// Turns what is heard alone up or down, and never up past full scale: a
/// hit in what was turned up to be heard at all is held there.
#[derive(Debug, Clone)]
pub struct Loud {
    ease: f32,
    lets_go: f32,
    gain: f32,
    most: f32,
}

impl Loud {
    pub fn new(rate: f32) -> Self {
        let pole = |seconds: f32| (-1.0 / (seconds * rate).max(1.0)).exp();
        Self {
            ease: pole(EASE_SECONDS),
            lets_go: pole(HOLD_SECONDS),
            gain: 1.0,
            most: 0.0,
        }
    }

    /// As it came at once: for a render.
    pub fn stop(&mut self) {
        (self.gain, self.most) = (1.0, 0.0);
    }

    /// The first `n` of `outs` turned by `db`. At nothing, once it is there,
    /// they are left as they are to the last bit. Allocates nothing.
    pub fn turn(&mut self, n: usize, db: f32, outs: &mut [Vec<f32>]) {
        if db == 0.0 && self.gain == 1.0 {
            return;
        }
        let to = 10f32.powf(db / 20.0);
        for i in 0..n {
            self.gain = to + (self.gain - to) * self.ease;
            let most = outs.iter().fold(0.0f32, |most, out| most.max(out[i].abs()));
            self.most = most.max(self.most * self.lets_go);
            // What was over full scale before it was turned up is left there.
            let room = 1.0 / self.most.max(1e-9);
            let gain = self.gain.min(room.max(1.0));
            outs.iter_mut().for_each(|out| out[i] *= gain);
        }
        if db == 0.0 && (self.gain - 1.0).abs() < 1e-4 {
            self.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(level: f32, db: f32) -> Vec<f32> {
        let mut loud = Loud::new(48_000.0);
        let mut outs = [vec![level; 24_000], vec![-level; 24_000]];
        loud.turn(24_000, db, &mut outs);
        assert!(outs[0].iter().zip(&outs[1]).all(|(l, r)| *l == -*r));
        outs[0].clone()
    }

    #[test]
    fn how_loud_goes_with_what_is_asked_to_be_heard_and_back() {
        for db in [-24.0, -3.0, 0.0, 1.0, 24.0] {
            assert_eq!(asked_db(hears_db(db) | 3 << 8 | 5), db);
        }
        assert_eq!(asked_db(hears_db(90.0)), 24.0);
        assert_eq!(asked_db(hears_db(-90.0)), -24.0);
        assert_eq!(hears_db(0.0), 0, "as it was before there was one");
    }

    #[test]
    fn it_is_turned_as_far_as_asked_with_no_step() {
        for (level, db, want) in [(0.01, 24.0, 0.1585), (0.5, -12.0, 0.1256)] {
            let out = turned(level, db);
            assert!((out[23_999] - want).abs() < 0.001, "{}", out[23_999]);
            let step = out.windows(2).map(|w| (w[1] - w[0]).abs());
            assert!(step.fold(0.0f32, f32::max) < 0.002);
        }
        assert!(turned(0.3, 0.0).iter().all(|s| *s == 0.3));
    }

    #[test]
    fn it_never_turns_a_sound_up_past_full_scale() {
        for level in [0.2, 0.9, 1.0] {
            let most = turned(level, 24.0).into_iter().fold(0.0f32, f32::max);
            assert!(most <= 1.0 + 1e-6, "{level}: {most}");
        }
        // One that is over already is not turned down for it.
        assert!(turned(1.5, 24.0).iter().all(|s| (*s - 1.5).abs() < 1e-6));
    }
}
