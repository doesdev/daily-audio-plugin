//! Level matching: a gain that holds what goes out as loud as what
//! came in, as the ear weighs it (`came`, `made`, the K weighting of
//! ITU-R BS.1770), so a change of setting is heard as a change of tone and
//! not as "louder, so better". It compares the two over a few tenths
//! of a second, never moves fast enough to act as a compressor, and
//! holds still once what comes in has stopped: what rings on after it
//! is the effect, and there is nothing to match it to.
//!
//! What stops and what only goes very quiet look alike at first: both
//! fall far under the level of late. They are told apart by what
//! follows (`Looks`). A quiet passage goes on at about its own level,
//! and what goes out goes on at about as much more or less than it.
//! What has stopped goes on falling, or leaves something ringing on
//! that falls against whatever is still coming in.

use crate::loudness::{Stage, weighting};
use crate::pole;

/// How long the two levels are averaged over.
const WINDOW_MS: f32 = 400.0;
/// How quickly the gain moves to where it should be.
const EASE_MS: f32 = 150.0;
/// The most it will turn anything up or down: 24 dB.
const REACH: f32 = 15.85;
/// Mean square below which there is nothing to match: -80 dB.
const FLOOR: f32 = 1e-8;
/// How far what comes in falls under its own level of late before it
/// counts as having stopped: 20 dB, as a mean square.
const STOPPED: f32 = 0.01;
/// How long its level is taken over, so that a low note coming to
/// nought twice a cycle has not stopped, and a click far over the note
/// it starts does not make a silence of the note.
const NOW_MS: f32 = 20.0;
/// How long its level of late takes to come down to a quieter passage:
/// three decibels a second.
const LATE_MS: f32 = 1450.0;

/// How long one look at what comes in and goes out is, how many of them
/// it takes to be sure of a quiet passage, and so how long that is.
const LOOK_MS: f32 = 200.0;
const LOOKS: usize = 5;
/// How far under the level of late a passage is before it is taken for a
/// new one: 14 dB. A little less than counts as having stopped, for one
/// that swings either side of that.
const QUIETER: f32 = 0.04;
/// How far under the level of late a passage can be and be told from a
/// silence with a hiss in it: 40 dB. Quieter ones are waited for.
const FAINTEST: f32 = 1e-4;
/// How far a passage's own level may fall from one look to the last: 6
/// dB in the time the looks take, where a room of seven seconds falls
/// as much.
const DYING: f32 = 0.25;
/// How far what goes out against what comes in may move over the looks,
/// either way, 4 dB, and down from the first to the last, 1.5: an echo
/// comes and goes, and a room dies away.
const UNEVEN: f32 = 2.51;
const SINKING: f32 = 0.71;

/// The last few looks at how loud what comes in and goes out are, for
/// telling a quiet passage from a silence.
#[derive(Debug, Clone, Copy, Default)]
struct Looks {
    kept: [(f32, f32); LOOKS],
    // What the look under way has summed, and how far on it is.
    sum: (f32, f32),
    at: u32,
}

impl Looks {
    #[inline]
    fn see(&mut self, heard: f32, made: f32, long: u32) -> bool {
        self.sum = (self.sum.0 + heard, self.sum.1 + made);
        self.at += 1;
        if self.at < long {
            return false;
        }
        self.kept.rotate_left(1);
        self.kept[LOOKS - 1] = (self.sum.0 / long as f32, self.sum.1 / long as f32);
        (self.sum, self.at) = ((0.0, 0.0), 0);
        true
    }

    /// How loud what comes in and goes out are, if they are a passage of
    /// their own under `late`, the level before it.
    fn quieter(&self, late: f32) -> Option<(f32, f32)> {
        let most = |by: fn(&(f32, f32)) -> f32| self.kept.iter().map(by).fold(0.0, f32::max);
        let least = |by: fn(&(f32, f32)) -> f32| self.kept.iter().map(by).fold(f32::MAX, f32::min);
        let against = |(heard, made): &(f32, f32)| made / heard.max(FLOOR);
        let loudest = most(|look| look.0);
        let last = self.kept[LOOKS - 1];
        let still = least(|look| look.0) > FLOOR.max(late * FAINTEST)
            && loudest < late * QUIETER
            && last.0 > loudest * DYING
            && most(|look| look.1) > FLOOR
            && most(against) < least(against) * UNEVEN
            && against(&last) > against(&self.kept[0]) * SINKING;
        still.then(|| {
            let mean =
                |by: fn(&(f32, f32)) -> f32| self.kept.iter().map(by).sum::<f32>() / LOOKS as f32;
            (mean(|look| look.0), mean(|look| look.1))
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Match {
    heard: f32,
    made: f32,
    target: f32,
    gain: f32,
    // How loud what comes in is now, and has been of late.
    now: f32,
    late: f32,
    looks: Looks,
    long: u32,
    window: f32,
    ease: f32,
    soon: f32,
    falls: f32,
    // How the ear weighs each side of what came in and of what goes
    // out.
    weights: [[[Stage; 2]; 2]; 2],
}

#[inline]
fn weighed([shelf, high]: &mut [Stage; 2], x: f32) -> f32 {
    let y = high.next(shelf.next(x as f64)) as f32;
    y * y
}

impl Match {
    pub fn new(rate: f32) -> Self {
        Self {
            heard: 0.0,
            made: 0.0,
            target: 1.0,
            gain: 1.0,
            now: 0.0,
            late: 0.0,
            looks: Looks::default(),
            long: (LOOK_MS * 0.001 * rate).max(1.0) as u32,
            window: pole(WINDOW_MS, rate),
            ease: pole(EASE_MS, rate),
            soon: pole(NOW_MS, rate),
            falls: pole(LATE_MS, rate),
            weights: [[weighting(rate as f64); 2]; 2],
        }
    }

    pub fn reset(&mut self) {
        (self.heard, self.made, self.target, self.gain) = (0.0, 0.0, 1.0, 1.0);
        (self.now, self.late, self.looks) = (0.0, 0.0, Looks::default());
        self.weights
            .as_flattened_mut()
            .as_flattened_mut()
            .iter_mut()
            .for_each(Stage::clear);
    }

    /// How much one sample of side `ch` of what came in weighs, for
    /// `next`: once for every sample, and summed over the two sides. It
    /// may then wait for as long as the plugin is late, as a number.
    #[inline]
    pub fn came(&mut self, ch: usize, x: f32) -> f32 {
        weighed(&mut self.weights[0][ch], x)
    }

    /// The same of what would go out.
    #[inline]
    pub fn made(&mut self, ch: usize, x: f32) -> f32 {
        weighed(&mut self.weights[1][ch], x)
    }

    /// The gain it is applying now.
    pub fn gain(&self) -> f32 {
        self.gain
    }

    /// How loud what came in and what would go out are just now, as mean
    /// squares, or `None` where either is next to nothing or what comes in
    /// has stopped: for a level to be set by once (`Block::matched`).
    pub fn powers(&self) -> Option<[f32; 2]> {
        let sounds = self.now > FLOOR && self.now > self.late * STOPPED;
        (sounds && self.heard > FLOOR && self.made > FLOOR).then_some([self.heard, self.made])
    }

    /// One frame: `heard` is what came in as `came` weighs it and `made`
    /// what would go out as `made` does, each summed over the channels.
    /// The gain to multiply what goes out by. It listens whether or
    /// not it is `on`, so switching it on does not start from nothing;
    /// off, the gain eases back to one.
    #[inline]
    pub fn next(&mut self, heard: f32, made: f32, on: bool) -> f32 {
        self.now = heard + (self.now - heard) * self.soon;
        if self.looks.see(heard, made, self.long)
            && let Some((heard, made)) = self.looks.quieter(self.late)
        {
            // It has gone quiet and not stopped, so what was before it is
            // let go of at once and not by a few decibels a second.
            (self.heard, self.made) = (heard, made);
            self.late = heard;
        }
        // Under the floor there is no quieter passage to come down to.
        if self.now > FLOOR {
            self.late = self.now.max(self.late * self.falls);
            if self.now > self.late * STOPPED {
                self.heard = heard + (self.heard - heard) * self.window;
                self.made = made + (self.made - made) * self.window;
            }
        }
        // With nothing coming in or nothing going out there is nothing
        // to compare: the last answer stands.
        if self.heard > FLOOR && self.made > FLOOR {
            self.target = (self.heard / self.made).sqrt().clamp(1.0 / REACH, REACH);
        }
        let to = if on { self.target } else { 1.0 };
        self.gain = to + (self.gain - to) * self.ease;
        self.gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Loudness;

    const RATE: f32 = 48_000.0;

    // Runs a sine of `level` in and `ratio` times that out for
    // `seconds`, and gives the gain at the end.
    fn settle(matcher: &mut Match, level: f32, ratio: f32, seconds: f32, on: bool) -> f32 {
        (0..(RATE * seconds) as usize).fold(1.0, |_, i| {
            let x = level * (i as f32 * 0.05).sin();
            matcher.next(x * x, x * x * ratio * ratio, on)
        })
    }

    #[test]
    fn it_says_how_loud_the_two_are_while_there_is_sound() {
        let mut matcher = Match::new(RATE);
        assert_eq!(matcher.powers(), None);
        settle(&mut matcher, 0.3, 2.0, 3.0, false);
        let [came, goes] = matcher.powers().expect("both are heard");
        assert!((goes / came - 4.0).abs() < 0.01, "{came} {goes}");
        assert!((came - 0.045).abs() < 0.001, "{came}");
        // Once it has stopped there is nothing to go by.
        settle(&mut matcher, 0.0, 1.0, 1.0, false);
        assert_eq!(matcher.powers(), None);
    }

    #[test]
    fn it_undoes_a_change_of_level_whichever_way_it_went() {
        let cases = [(2.0, 0.5), (0.25, 4.0), (1.0, 1.0), (4.0, 0.25)];

        for (ratio, want) in cases {
            let gain = settle(&mut Match::new(RATE), 0.3, ratio, 3.0, true);
            assert!((gain - want).abs() < want * 0.01, "{ratio}: {gain}");
        }
    }

    #[test]
    fn it_holds_through_silence_and_does_not_chase_noise() {
        let mut matcher = Match::new(RATE);
        let before = settle(&mut matcher, 0.3, 2.0, 3.0, true);
        let after = settle(&mut matcher, 0.0, 2.0, 3.0, true);

        assert!((after - before).abs() < 0.01, "{before} then {after}");
    }

    #[test]
    fn it_never_reaches_past_24_db() {
        let up = settle(&mut Match::new(RATE), 0.3, 0.001, 3.0, true);
        let down = settle(&mut Match::new(RATE), 0.001, 1000.0, 3.0, true);

        assert!((up - REACH).abs() < 0.2, "{up}");
        assert!((down - 1.0 / REACH).abs() < 0.01, "{down}");
    }

    #[test]
    fn off_it_listens_but_leaves_the_level_alone_and_on_it_is_ready() {
        let mut matcher = Match::new(RATE);
        let off = settle(&mut matcher, 0.3, 2.0, 3.0, false);
        assert!((off - 1.0).abs() < 1e-6, "{off}");

        // Already knows the answer: it is there within its ease.
        let on = settle(&mut matcher, 0.3, 2.0, 1.0, true);
        assert!((on - 0.5).abs() < 0.01, "{on}");
    }

    #[test]
    fn it_moves_too_slowly_to_be_a_compressor() {
        let mut matcher = Match::new(RATE);
        settle(&mut matcher, 0.3, 1.0, 2.0, true);
        // A sudden doubling: a millisecond later it has barely moved.
        let soon = settle(&mut matcher, 0.3, 2.0, 0.001, true);

        assert!(soon > 0.99, "{soon}");
    }

    // Two notes and a hiss, the lower note `low` times as loud going out,
    // as a plugin that is one shelf of bass would have it: how much
    // louder it is said to be than what came in, once matched, in LU.
    fn louder_with_more_bass(low: f32) -> f32 {
        let mut matcher = Match::new(RATE);
        let mut meters = [Loudness::new(RATE), Loudness::new(RATE)];
        let mut hiss = 0.3f32;
        for i in 0..(RATE * 6.0) as usize {
            let note = |hz: f32| (std::f32::consts::TAU * hz * i as f32 / RATE).sin();
            hiss = (hiss * 97.31 + 0.1).fract();
            let rest = 0.1 * note(900.0) + 0.05 * (hiss - 0.5);
            let x = 0.2 * note(50.0) + rest;
            let y = 0.2 * low * note(50.0) + rest;
            let came = matcher.came(0, x) + matcher.came(1, x);
            let made = matcher.made(0, y) + matcher.made(1, y);
            let gain = matcher.next(came, made, true);
            // Once it has settled.
            if i as f32 > RATE * 3.0 {
                meters[0].next(x, x);
                meters[1].next(y * gain, y * gain);
            }
        }
        meters[1].integrated() - meters[0].integrated()
    }

    #[test]
    fn it_matches_how_loud_the_sound_is_heard_to_be_and_not_its_level() {
        for low in [0.25, 1.0, 4.0] {
            let off = louder_with_more_bass(low);
            assert!(off.abs() < 0.1, "the bass at {low}: {off} LU");
        }
    }

    // A phrase that stops, into an echo as loud as the phrase that
    // halves every quarter second: the least and the most the gain
    // comes to from the stop on, in dB from where it stood. `hiss` is
    // what still comes in once the phrase is over.
    fn through_a_tail(hiss: f32, seconds: f32) -> (f32, f32) {
        let mut matcher = Match::new(RATE);
        let before = settle(&mut matcher, 0.3, 1.4, 3.0, true);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        for i in 0..(RATE * seconds) as usize {
            let turn = (i as f32 * 0.05).sin();
            let came = hiss * turn;
            let rings = 0.3 * 0.5f32.powf(i as f32 / (0.25 * RATE)) * turn;
            let made = came * came + rings * rings;
            let gain = matcher.next(came * came, made, true);
            let moved = 20.0 * (gain / before).log10();
            (least, most) = (least.min(moved), most.max(moved));
        }
        (least, most)
    }

    #[test]
    fn what_rings_on_after_a_phrase_is_not_turned_down_for_it() {
        for (hiss, seconds) in [(0.0, 6.0), (0.0003, 6.0)] {
            let (least, most) = through_a_tail(hiss, seconds);
            assert!(
                least > -1.5 && most < 1.5,
                "over hiss of {hiss} the gain went from {least:.1} to {most:.1} dB"
            );
        }
    }

    #[test]
    fn a_passage_that_is_only_quieter_is_matched_as_itself() {
        let mut matcher = Match::new(RATE);
        settle(&mut matcher, 0.3, 0.5, 3.0, true);
        // Thirty decibels down, where what goes out is four times what
        // comes in, as a compressor's make-up would have it.
        let gain = settle(&mut matcher, 0.01, 4.0, 8.0, true);

        assert!((gain - 0.25).abs() < 0.01, "{gain}");
    }

    // How long after a passage falls by `down` decibels the gain is
    // within a decibel of what the quiet one wants, and stays there, in
    // seconds. What went out was half of what came in, and is then four
    // times it, moving a little as music does.
    fn until_right_after(down: f32) -> f32 {
        let mut matcher = Match::new(RATE);
        settle(&mut matcher, 0.3, 0.5, 3.0, true);
        let quiet = 0.3 * 10f32.powf(-down / 20.0);
        let mut last_wrong = 0;
        for i in 0..(RATE * 6.0) as usize {
            let t = i as f32 / RATE;
            let swell = 1.0 + 0.3 * (std::f32::consts::TAU * 1.7 * t).sin();
            let x = quiet * swell * (i as f32 * 0.05).sin();
            let ratio = 4.0 + 0.4 * (std::f32::consts::TAU * 0.9 * t).sin();
            let gain = matcher.next(x * x, x * x * ratio * ratio, true);
            if (20.0 * (gain / 0.25).log10()).abs() > 1.0 {
                last_wrong = i;
            }
        }
        last_wrong as f32 / RATE
    }

    #[test]
    fn after_a_big_fall_the_new_answer_is_taken_soon() {
        for down in [21.0, 26.0, 30.0, 38.0] {
            let after = until_right_after(down);
            assert!(after < 1.8, "{down} dB down: right after {after:.2} s");
        }
    }

    // As `through_a_tail`, over a sound that goes on coming in thirty-six
    // decibels under the phrase, all of it 1.4 times as loud going out:
    // what the gain comes to over four seconds of `rings`, in dB from
    // where it stood.
    fn over_a_room(rings: impl Fn(f32) -> f32) -> (f32, f32) {
        let mut matcher = Match::new(RATE);
        let before = settle(&mut matcher, 0.3, 1.4, 3.0, true);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        for i in 0..(RATE * 4.0) as usize {
            let turn = (i as f32 * 0.05).sin();
            let came = 0.3 * 0.0158 * turn;
            let wet = 0.3 * rings(i as f32 / RATE) * turn;
            let gain = matcher.next(came * came, 1.96 * came * came + wet * wet, true);
            let moved = 20.0 * (gain / before).log10();
            (least, most) = (least.min(moved), most.max(moved));
        }
        (least, most)
    }

    #[test]
    fn a_tail_over_a_sound_that_goes_on_is_left_as_it_is_too() {
        // A second and a half of room, five seconds of it, and an echo
        // each half second and each third of one, six decibels less each
        // time.
        let room = |t: f32, seconds: f32| 10f32.powf(-3.0 * t / seconds);
        let echo = |t: f32, every: f32| match t % every < 0.12 {
            true => 0.5f32.powf((t / every).floor()),
            false => 0.0,
        };
        type Rings<'a> = &'a dyn Fn(f32) -> f32;
        let cases: [(&str, Rings); 4] = [
            ("a short room", &|t| room(t, 1.5)),
            ("a long room", &|t| room(t, 5.0)),
            ("an echo", &|t| echo(t, 0.5)),
            ("a quick echo", &|t| echo(t, 0.33)),
        ];
        for (name, rings) in cases {
            let (least, most) = over_a_room(rings);
            assert!(
                least > -1.5 && most < 1.5,
                "{name}: the gain went from {least:.1} to {most:.1} dB"
            );
        }
    }

    #[test]
    fn a_click_at_the_start_of_a_note_does_not_make_the_note_a_silence() {
        // A pick's click, two milliseconds long and well over the note
        // it starts, twice a second; what goes out is twice what came.
        let mut matcher = Match::new(RATE);
        let mut hiss = 0.3f32;
        let mut gain = 1.0;
        for i in 0..(RATE * 6.0) as usize {
            let t = (i % (RATE * 0.5) as usize) as f32 / RATE;
            hiss = (hiss * 97.31 + 0.1).fract();
            let click = 1.6 * (hiss - 0.5) * (-t / 0.002).exp();
            let note = 0.3 * 10f32.powf(-1.5 * t) * (std::f32::consts::TAU * 220.0 * t).sin();
            // Only the note is louder going out, and most of it is
            // under where the click stood by twenty decibels.
            let came = matcher.came(0, click + note);
            let late = if t > 0.3 { 6.0 } else { 1.0 };
            let made = matcher.made(0, click + late * note);
            gain = matcher.next(came, made, true);
        }
        assert!(gain < 0.8, "{gain}");
    }

    #[test]
    fn between_the_notes_of_a_bass_it_goes_on_listening() {
        // The lowest string of a bass comes to nought eighty times a
        // second, and that is not silence.
        let mut matcher = Match::new(RATE);
        let gain = (0..(RATE * 3.0) as usize).fold(1.0, |_, i| {
            let x = 0.3 * (std::f32::consts::TAU * 30.0 * i as f32 / RATE).sin();
            matcher.next(x * x, 4.0 * x * x, true)
        });

        assert!((gain - 0.5).abs() < 0.01, "{gain}");
    }
}
