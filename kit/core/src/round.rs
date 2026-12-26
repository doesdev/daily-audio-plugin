//! Where in the round the song stands: a beat, a bar or a few bars,
//! for a plugin that holds each place in it to the same place before.
//! The host says, and where it says nothing of its place a beat of the
//! plugin's own runs on. Force of Habit was the first on it.

use crate::Transport;

/// The tempo taken where the host tells none. Any would do; at 120 a
/// bar is two seconds to the sample, and the suite's sidechain, whose
/// hits come round every two seconds alike, would rightly be found to
/// have nothing out of the ordinary in it.
pub const OWN_TEMPO: f64 = 100.0;

/// How long a round is: what each choice of Round is, in quarter
/// notes, in bars of `bar` of them.
pub fn round_beats(choice: usize, bar: f64) -> f64 {
    match choice {
        0 => 1.0,
        1 => 2.0,
        2 => bar,
        3 => bar * 2.0,
        _ => bar * 4.0,
    }
}

/// A block's place: where its first sample is in quarter notes from
/// the start of some round, how far each sample moves on, and how
/// long a round and a beat are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub from: f64,
    pub step: f64,
    pub round: f64,
    pub beat: f64,
}

impl Place {
    /// How far round the sample `i` is, from 0 to 1, `late` samples
    /// ago.
    pub fn at(&self, i: usize, late: usize) -> f64 {
        let beats = self.from + (i as f64 - late as f64) * self.step;
        (beats / self.round).rem_euclid(1.0)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Clock {
    own: f64,
}

impl Clock {
    pub fn reset(&mut self) {
        self.own = 0.0;
    }

    /// Where a block of `frames` stands, and nothing while the song
    /// is stopped, when a place in it means nothing.
    pub fn place(
        &mut self,
        transport: &Transport,
        choice: usize,
        frames: usize,
        rate: f32,
    ) -> Option<Place> {
        let tempo = transport
            .tempo
            .filter(|t| t.is_finite() && *t > 0.0)
            .unwrap_or(OWN_TEMPO)
            .clamp(10.0, 1_000.0);
        let step = tempo / (60.0 * rate as f64);
        let (top, under) = transport
            .signature
            .filter(|(top, under)| *top > 0 && *under > 0)
            .unwrap_or((4, 4));
        let beat = 4.0 / under as f64;
        let bar = top as f64 * beat;
        let round = round_beats(choice, bar);
        let from = match transport.beats.filter(|b| b.is_finite()) {
            Some(beats) => {
                if !transport.playing {
                    return None;
                }
                // Counted from where the host says the bar began, so
                // that a bar starts a round wherever it stands.
                let began = transport
                    .bar
                    .filter(|b| b.is_finite())
                    .unwrap_or((beats / bar).floor() * bar);
                (began / bar).round() * bar + (beats - began)
            }
            None => {
                let from = self.own;
                // Four of the longest rounds, so it never grows large.
                self.own = (from + step * frames as f64) % (bar * 16.0);
                from
            }
        };
        Some(Place {
            from,
            step,
            round,
            beat,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_is_as_long_as_its_choice_in_the_bar_it_is_in() {
        for (choice, bar, beats) in [
            (0, 4.0, 1.0),
            (1, 4.0, 2.0),
            (2, 3.0, 3.0),
            (3, 4.0, 8.0),
            (4, 3.5, 14.0),
        ] {
            assert_eq!(round_beats(choice, bar), beats, "choice {choice}");
        }
    }

    #[test]
    fn a_bar_starts_a_round_where_the_host_says_it_began() {
        let transport = Transport {
            playing: true,
            tempo: Some(120.0),
            beats: Some(9.0),
            bar: Some(8.0),
            signature: Some((4, 4)),
            ..Transport::default()
        };
        let place = Clock::default().place(&transport, 2, 64, 48_000.0).unwrap();
        assert!((place.at(0, 0) - 0.25).abs() < 1e-9);
        assert!((place.step - 120.0 / 60.0 / 48_000.0).abs() < 1e-12);
    }

    #[test]
    fn a_stopped_song_has_no_place() {
        let transport = Transport {
            playing: false,
            tempo: Some(120.0),
            beats: Some(3.0),
            ..Transport::default()
        };
        assert!(
            Clock::default()
                .place(&transport, 2, 64, 48_000.0)
                .is_none()
        );
    }

    #[test]
    fn with_no_place_from_the_host_its_own_beat_runs_on() {
        let mut clock = Clock::default();
        let transport = Transport::default();
        let first = clock.place(&transport, 2, 48_000, 48_000.0).unwrap();
        let second = clock.place(&transport, 2, 48_000, 48_000.0).unwrap();
        assert_eq!(first.from, 0.0);
        assert!((second.from - OWN_TEMPO / 60.0).abs() < 1e-9);
    }
}
