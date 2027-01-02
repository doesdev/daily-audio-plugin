//! A crowd of echoes played: what came in, kept, and read again at
//! each tap of a pattern, a number of rounds of a number of voices,
//! each at a fixed distance back and with a gain on each side. A tap
//! is a plain copy, so nothing is bent in pitch; a new pattern fades
//! in as the old one fades out. Each round loses its top once more
//! than the round before it. Slow Clap's repeats were played this way
//! before it was here, and Of Two Minds plays its two crowds by it.

use crate::Smooth;
use std::f64::consts::TAU;

/// How many samples are worked at a time.
pub const TAP_PIECE: usize = 32;
/// The most voices a round can have, and the most rounds.
pub const MOST_TAP_VOICES: usize = 12;
pub const MOST_TAP_ROUNDS: usize = 12;

// How long one pattern takes to give way to the next, and how fast
// Tone is followed, in ms.
const FADE_MS: f32 = 30.0;
const EASE_MS: f32 = 20.0;
// Claps nearer than this add up as one sound does, and further apart
// as separate ones do. In truth it depends on the pitch: a bass note's
// add from further apart and a hiss's hardly at all, so this stands
// between them.
const TOGETHER_MS: f64 = 0.3;
/// Tone at or over this is no filter at all.
pub const TAP_OPEN_HZ: f32 = 19_990.0;

/// One tap: how far back it reads, in samples, and its gain on the
/// left and on the right.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct EchoTap {
    pub back: usize,
    pub gains: [f32; 2],
}

/// Every tap there is: `taps[round][voice]`, of which the first
/// `rounds` and in each the first `voices` are played.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Taps {
    pub voices: usize,
    pub rounds: usize,
    pub taps: [[EchoTap; MOST_TAP_VOICES]; MOST_TAP_ROUNDS],
}

impl Taps {
    /// None at all.
    pub const NONE: Taps = Taps {
        voices: 0,
        rounds: 0,
        taps: [[EchoTap {
            back: 0,
            gains: [0.0; 2],
        }; MOST_TAP_VOICES]; MOST_TAP_ROUNDS],
    };
}

/// How loud each of a round's voices is to be, so that the round is as
/// loud scattered as it is in step: apart, their powers add; together,
/// their heights do. `off` is where each falls, in beats.
pub fn tap_share(off: &[f64], beat_ms: f64) -> f64 {
    let n = off.len() as f64;
    let together: f64 = off
        .iter()
        .flat_map(|a| off.iter().map(move |b| (a - b).abs()))
        .map(|apart| (-apart * beat_ms / TOGETHER_MS).exp())
        .sum();
    // Each voice counts itself, so this is n apart and n squared
    // together.
    1.0 / together.max(n).sqrt()
}

pub struct TapEcho {
    rate: f32,
    kept: [Vec<f32>; 2],
    at: usize,
    // How much has been kept since it was last told to forget: what
    // lies further back than this is another time's and not played.
    heard: usize,
    started: bool,
    now: Box<Taps>,
    was: Box<Taps>,
    // How far `now` has taken over from `was`, 0 to 1.
    taken: f32,
    tone: Smooth,
    dulled: [[f64; 2]; MOST_TAP_ROUNDS],
}

// What one sample of Tone's filter takes of the new.
fn open(hz: f32, rate: f32) -> f32 {
    match hz >= TAP_OPEN_HZ {
        true => 1.0,
        false => (1.0 - (-TAU * hz as f64 / rate as f64).exp()) as f32,
    }
}

impl TapEcho {
    /// One that can read as far back as `longest_s` seconds.
    pub fn new(rate: f32, longest_s: f64) -> Self {
        let long = (longest_s * rate as f64).ceil() as usize + 2 * TAP_PIECE;
        Self {
            rate,
            kept: [vec![0.0; long], vec![0.0; long]],
            at: 0,
            heard: 0,
            started: false,
            now: Box::new(Taps::NONE),
            was: Box::new(Taps::NONE),
            taken: 1.0,
            tone: Smooth::new(1.0, EASE_MS, rate),
            dulled: [[0.0; 2]; MOST_TAP_ROUNDS],
        }
    }

    /// Forgets what was played, without touching what is kept.
    pub fn reset(&mut self) {
        self.heard = 0;
        self.started = false;
        self.taken = 1.0;
        self.dulled = [[0.0; 2]; MOST_TAP_ROUNDS];
    }

    /// Whether a pattern is still giving way to the one put after it.
    pub fn changing(&self) -> bool {
        self.taken < 1.0
    }

    /// Whether a pattern has been put since it was made or reset.
    pub fn started(&self) -> bool {
        self.started
    }

    /// Plays `taps` from now on. The first since a reset is there at
    /// once, with Tone at `tone_hz`; any later one fades in over 30 ms,
    /// and one put while another fades takes its place at once.
    pub fn put(&mut self, taps: &Taps, tone_hz: f32) {
        let first = !self.started;
        std::mem::swap(&mut self.now, &mut self.was);
        *self.now = *taps;
        self.now.voices = self.now.voices.min(MOST_TAP_VOICES);
        self.now.rounds = self.now.rounds.min(MOST_TAP_ROUNDS);
        self.taken = if first { 1.0 } else { 0.0 };
        if first {
            self.tone.snap(open(tone_hz, self.rate));
        }
        self.started = true;
    }

    /// The taps that fall in the next `n` samples, no more than
    /// `TAP_PIECE`, given what comes in over them, and the round by
    /// round dulling eased towards `tone_hz`.
    pub fn next(
        &mut self,
        ins: &[[f32; TAP_PIECE]; 2],
        n: usize,
        tone_hz: f32,
    ) -> [[f32; TAP_PIECE]; 2] {
        let long = self.kept[0].len();
        for (kept, x) in self.kept.iter_mut().zip(ins) {
            let first = n.min(long - self.at);
            kept[self.at..self.at + first].copy_from_slice(&x[..first]);
            kept[..n - first].copy_from_slice(&x[first..n]);
        }
        self.heard = (self.heard + n).min(long);

        let mut rounds = [[[0.0f32; TAP_PIECE]; 2]; MOST_TAP_ROUNDS];
        let mut comes = [1.0f32; TAP_PIECE];
        if self.taken < 1.0 {
            let by = 1.0 / (FADE_MS * 0.001 * self.rate).max(1.0);
            for c in &mut comes[..n] {
                self.taken = (self.taken + by).min(1.0);
                *c = self.taken;
            }
            let goes = comes.map(|c| 1.0 - c);
            self.gather(&self.was, &goes, n, &mut rounds);
        }
        self.gather(&self.now, &comes, n, &mut rounds);
        self.at = (self.at + n) % long;

        // Each round is dulled once more than the one before: the last
        // goes through its own filter and every earlier one's.
        let to = open(tone_hz, self.rate);
        let mut out = [[0.0f32; TAP_PIECE]; 2];
        for i in 0..n {
            let open = self.tone.next(to) as f64;
            let mut sum = [0.0f64; 2];
            for (round, dulled) in rounds.iter().zip(&mut self.dulled).rev() {
                for ((sum, dulled), x) in sum.iter_mut().zip(dulled).zip(round) {
                    *dulled += open * (x[i] as f64 + *sum - *dulled);
                    *sum = *dulled;
                }
            }
            out[0][i] = sum[0] as f32;
            out[1][i] = sum[1] as f32;
        }
        out
    }

    fn gather(
        &self,
        taps: &Taps,
        gain: &[f32; TAP_PIECE],
        n: usize,
        rounds: &mut [[[f32; TAP_PIECE]; 2]; MOST_TAP_ROUNDS],
    ) {
        let long = self.kept[0].len();
        for (row, out) in taps.taps[..taps.rounds].iter().zip(rounds) {
            for tap in &row[..taps.voices] {
                // Sample `i` of this piece was kept `n - i` before the
                // end of what has been heard.
                let skip = (tap.back + n).saturating_sub(self.heard).min(n);
                let from = (self.at + long - tap.back % long) % long;
                for ((kept, out), g) in self.kept.iter().zip(out.iter_mut()).zip(tap.gains) {
                    if from + n <= long {
                        let heard = &kept[from..from + n];
                        for i in skip..n {
                            out[i] += heard[i] * gain[i] * g;
                        }
                    } else {
                        for i in skip..n {
                            out[i] += kept[(from + i) % long] * gain[i] * g;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn one(back: usize, gains: [f32; 2]) -> Taps {
        let mut taps = Taps::NONE;
        taps.voices = 1;
        taps.rounds = 1;
        taps.taps[0][0] = EchoTap { back, gains };
        taps
    }

    // Plays `x` on both sides through `echo`, a piece at a time.
    fn play(echo: &mut TapEcho, x: &[f32], tone_hz: f32) -> [Vec<f32>; 2] {
        let mut out = [Vec::new(), Vec::new()];
        for piece in x.chunks(TAP_PIECE) {
            let mut ins = [[0.0f32; TAP_PIECE]; 2];
            ins[0][..piece.len()].copy_from_slice(piece);
            ins[1][..piece.len()].copy_from_slice(piece);
            let got = echo.next(&ins, piece.len(), tone_hz);
            for (out, got) in out.iter_mut().zip(got) {
                out.extend_from_slice(&got[..piece.len()]);
            }
        }
        out
    }

    #[test]
    fn a_tap_is_the_sound_itself_as_far_back_as_it_is_set_at_its_gains() {
        let mut echo = TapEcho::new(RATE, 1.0);
        echo.put(&one(1_000, [0.5, -0.25]), 20_000.0);
        let x: Vec<f32> = (0..4_000)
            .map(|i| ((i * 7919) % 97) as f32 / 97.0 - 0.5)
            .collect();
        let [l, r] = play(&mut echo, &x, 20_000.0);
        for i in 0..4_000 {
            let was = if i >= 1_000 { x[i - 1_000] } else { 0.0 };
            assert_eq!(l[i], was * 0.5, "left at {i}");
            assert_eq!(r[i], was * -0.25, "right at {i}");
        }
    }

    #[test]
    fn nothing_from_before_a_reset_is_played_after_it() {
        let mut echo = TapEcho::new(RATE, 1.0);
        echo.put(&one(2_000, [1.0, 1.0]), 20_000.0);
        play(&mut echo, &[1.0; 1_000], 20_000.0);
        echo.reset();
        echo.put(&one(2_000, [1.0, 1.0]), 20_000.0);
        let [l, _] = play(&mut echo, &[0.0; 3_000], 20_000.0);
        assert!(l.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn a_new_pattern_fades_in_over_thirty_ms_with_no_step() {
        let mut echo = TapEcho::new(RATE, 1.0);
        echo.put(&one(100, [1.0, 1.0]), 20_000.0);
        play(&mut echo, &[1.0; 2_000], 20_000.0);
        echo.put(&one(200, [0.0, 0.0]), 20_000.0);
        assert!(echo.changing());
        let [l, _] = play(&mut echo, &[1.0; 2_000], 20_000.0);
        let steps = l
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(steps < 0.001, "the fade stepped by {steps}");
        let gone = (0.030 * RATE) as usize + TAP_PIECE;
        assert!(l[gone..].iter().all(|x| *x == 0.0));
        assert!(!echo.changing());
    }

    #[test]
    fn each_round_is_duller_than_the_one_before() {
        let mut taps = Taps::NONE;
        taps.voices = 1;
        taps.rounds = 3;
        for (r, row) in taps.taps.iter_mut().take(3).enumerate() {
            row[0] = EchoTap {
                back: 2_000 * (r + 1),
                gains: [1.0, 1.0],
            };
        }
        let mut echo = TapEcho::new(RATE, 1.0);
        echo.put(&taps, 2_000.0);
        let mut x = vec![0.0f32; 8_000];
        x[0] = 1.0;
        let [l, _] = play(&mut echo, &x, 2_000.0);
        let peaks: Vec<f32> = (1..4)
            .map(|r| {
                l[2_000 * r..2_000 * r + 1_000]
                    .iter()
                    .fold(0.0, |m, x| x.abs().max(m))
            })
            .collect();
        assert!(peaks[0] > peaks[1] && peaks[1] > peaks[2], "{peaks:?}");
    }

    #[test]
    fn a_round_is_as_loud_in_step_as_scattered() {
        // Apart, the powers add; together, the heights.
        let apart = tap_share(&[0.0, 0.25, 0.5, 0.75], 400.0);
        let together = tap_share(&[0.0; 4], 400.0);
        assert!((apart - 0.5).abs() < 1e-6 && (together - 0.25).abs() < 1e-9);
    }
}
