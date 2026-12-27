//! What is worth a person's while in all that was read, in words.

use crate::trials::Readings;
use kit::look::Cost;
use kit_probe::{Swept, point_hz};

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// For whoever reads it by code: never changed once shipped.
    pub kind: &'static str,
    /// Whether something is wrong, or only worth knowing.
    pub wrong: bool,
    pub said: String,
}

/// What the music told, as far as it is looked through here.
#[derive(Debug, Clone, Default)]
pub struct Heard {
    pub loudness: [f32; 2],
    pub true_peaks: [f32; 2],
    pub no_number: u64,
    pub cost: Cost,
    pub upside_down: bool,
}

/// A pitch in words.
pub fn hz(hz: f64) -> String {
    match hz {
        hz if hz >= 9_950.0 => format!("{:.0} kHz", hz / 1000.0),
        hz if hz >= 1000.0 => format!("{:.1} kHz", hz / 1000.0),
        hz => format!("{hz:.0} Hz"),
    }
}

// Where the sound is, and only where most of its pitches agree on it:
// a filter holds some back, or has some lead, by amounts of their own,
// and what is late is late by one amount whatever the pitch.
fn untold_ms(swept: &Swept) -> f64 {
    let top = swept.gain_db.iter().copied().fold(f32::MIN, f32::max);
    let mut late: Vec<f32> = (0..swept.gain_db.len())
        .filter(|k| (200.0..15_000.0).contains(&point_hz(*k)) && swept.gain_db[*k] > top - 20.0)
        .map(|k| swept.delay_ms[k])
        .collect();
    late.sort_by(f32::total_cmp);
    let [low, high] =
        [late.len() / 10, late.len() * 9 / 10].map(|k| late.get(k).copied().unwrap_or(0.0) as f64);
    // Whichever of the two is nearer none, unless none is between them.
    let least = match (low > 0.0, high < 0.0) {
        (true, _) => low,
        (_, true) => high,
        _ => 0.0,
    };
    match high - low < least.abs() {
        true => least,
        false => 0.0,
    }
}

/// What the tests say, and what the music does.
pub fn found(test: &Readings, heard: Option<&Heard>) -> Vec<Found> {
    let mut out = Vec::new();
    let mut say = |kind, wrong, said: String| out.push(Found { kind, wrong, said });
    if let Some(heard) = heard {
        if heard.no_number > 0 {
            say(
                "no-number",
                true,
                "Something that is not a number came out".into(),
            );
        }
        if heard.cost.worst > 0.7 {
            say(
                "cost-spike",
                true,
                format!(
                    "One block took {:.0}% of the time there is for it",
                    heard.cost.worst * 100.0
                ),
            );
        }
        let [before, after] = heard.true_peaks;
        if after > 0.0 && before <= 0.0 {
            say(
                "over",
                true,
                format!("The wave comes out {after:.1} dB over full scale, and did not go in so"),
            );
        }
        let [before, after] = heard.loudness;
        if before > -60.0 && after > -60.0 && (after - before).abs() >= 1.0 {
            let louder = after - before;
            say(
                "level",
                false,
                format!(
                    "The music comes out {:.1} LU {}, which is heard before anything else it does",
                    louder.abs(),
                    if louder > 0.0 { "louder" } else { "quieter" }
                ),
            );
        }
    }
    let upside_down = match &test.swept {
        Some([left, _]) => left.upside_down,
        None => heard.is_some_and(|heard| heard.upside_down),
    };
    if upside_down {
        say("upside-down", false, "It comes out upside down".into());
    }
    if let Some([left, right]) = &test.swept {
        let (a, b) = (untold_ms(left), untold_ms(right));
        let late = if a.abs() < b.abs() { a } else { b };
        if late.abs() * test.rate / 1000.0 > 3.0 {
            let than = if test.aloud {
                "than the host makes up for"
            } else {
                "than it tells the host"
            };
            say(
                "untold-latency",
                !test.aloud,
                format!(
                    "It is {:.2} ms {} {than}",
                    late.abs(),
                    if late > 0.0 { "later" } else { "earlier" }
                ),
            );
        }
        let top = left.gain_db.iter().copied().fold(f32::MIN, f32::max);
        let unlike = (0..left.gain_db.len())
            .filter(|k| left.gain_db[*k] > top - 30.0 && point_hz(*k) < 18_000.0)
            .map(|k| (left.gain_db[k] - right.gain_db[k], point_hz(k)))
            .max_by(|(a, _), (b, _)| a.abs().total_cmp(&b.abs()));
        if let Some((by, at)) = unlike.filter(|(by, _)| by.abs() > 0.5) {
            say(
                "sides-unlike",
                false,
                format!(
                    "Given the same, left and right come out {:.1} dB apart at {}",
                    by.abs(),
                    hz(at)
                ),
            );
        }
    }
    if let Some((by, at)) = test.rendered.filter(|(by, _)| by.abs() > 0.5) {
        say(
            "render-differs",
            false,
            format!(
                "A render has {:.1} dB {} than is playing at {}",
                by.abs(),
                if by > 0.0 { "more" } else { "less" },
                hz(at)
            ),
        );
    }
    let folded = test
        .tones
        .iter()
        .max_by(|a, b| a.folded_heard_db.total_cmp(&b.folded_heard_db));
    if let Some(tone) = folded.filter(|tone| tone.folded_heard_db > -70.0) {
        say(
            "folds-back",
            tone.folded_heard_db > -50.0,
            format!(
                "Harmonics of a note at {} fold back to where they are heard, {:.0} dB under it",
                hz(tone.hz),
                -tone.folded_heard_db
            ),
        );
    }
    let standing = test
        .hush
        .iter()
        .flatten()
        .map(|hush| hush.standing)
        .chain(test.tones.iter().map(|tone| tone.standing))
        .fold(0.0, f64::max);
    if standing > 1e-3 {
        say(
            "standing",
            true,
            format!(
                "The wave stands {:.1}% of full scale off nought",
                standing * 100.0
            ),
        );
    }
    let hush = test.hush.iter().flatten().map(|hush| hush.level_db);
    if let Some(level) = hush.max_by(f64::total_cmp).filter(|level| *level > -110.0) {
        say(
            "makes-noise",
            false,
            format!("With nothing going in, {level:.0} dB comes out"),
        );
    }
    if let Some(apart) = test.blocks_apart_db.filter(|apart| *apart > -60.0) {
        say(
            "block-size",
            apart > -40.0,
            format!(
                "The size of the host's block changes the sound, {:.0} dB under it",
                -apart
            ),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_probe::{Hushed, POINTS, Tone};

    fn flat() -> Swept {
        Swept {
            gain_db: vec![0.0; POINTS],
            phase: vec![0.0; POINTS],
            delay_ms: vec![0.0; POINTS],
            harmonics_db: vec![vec![-120.0; POINTS]; 6],
            powers_db: vec![vec![-120.0; POINTS]; 6],
            late: 0.0,
            upside_down: false,
        }
    }

    fn clean() -> Readings {
        Readings {
            rate: 48_000.0,
            level_db: -18.0,
            swept: Some([flat(), flat()]),
            rendered: Some((0.1, 1000.0)),
            blocks_apart_db: Some(-140.0),
            ..Readings::default()
        }
    }

    fn kinds(test: &Readings, heard: Option<&Heard>) -> Vec<&'static str> {
        found(test, heard).iter().map(|found| found.kind).collect()
    }

    #[test]
    fn what_does_nothing_wrong_is_told_nothing() {
        assert!(kinds(&clean(), Some(&Heard::default())).is_empty());
    }

    #[test]
    fn each_thing_that_is_the_matter_is_told_once() {
        let swept = |change: fn(&mut Swept)| {
            let (mut left, mut right) = (flat(), flat());
            change(&mut left);
            change(&mut right);
            Some([left, right])
        };
        let mut unlike = flat();
        unlike.gain_db[120] = 2.0;
        let tone = Tone {
            hz: 10_000.0,
            gain_db: 0.0,
            harmonics_db: -40.0,
            folded_db: -45.0,
            folded_heard_db: -45.0,
            rest_db: -39.0,
            standing: 0.0,
        };
        let hush = Hushed {
            level_db: -80.0,
            peak_db: -70.0,
            standing: 0.01,
        };
        let cases = [
            (
                "untold-latency",
                Readings {
                    swept: swept(|s| s.delay_ms = vec![1.0; POINTS]),
                    ..clean()
                },
            ),
            (
                "upside-down",
                Readings {
                    swept: swept(|s| s.upside_down = true),
                    ..clean()
                },
            ),
            (
                "sides-unlike",
                Readings {
                    swept: Some([flat(), unlike]),
                    ..clean()
                },
            ),
            (
                "render-differs",
                Readings {
                    rendered: Some((-2.0, 12_000.0)),
                    ..clean()
                },
            ),
            (
                "folds-back",
                Readings {
                    tones: vec![tone],
                    ..clean()
                },
            ),
            (
                "block-size",
                Readings {
                    blocks_apart_db: Some(-30.0),
                    ..clean()
                },
            ),
        ];
        for (kind, test) in cases {
            assert_eq!(kinds(&test, None), [kind]);
        }
        let hums = Readings {
            hush: Some([hush; 2]),
            ..clean()
        };
        assert_eq!(kinds(&hums, None), ["standing", "makes-noise"]);
    }

    #[test]
    fn a_filter_that_holds_some_pitches_back_is_not_called_late() {
        let mut low = flat();
        for (k, ms) in low.delay_ms.iter_mut().enumerate() {
            *ms = if point_hz(k) < 3000.0 { 2.0 } else { 0.0 };
        }
        let test = Readings {
            swept: Some([low.clone(), low]),
            ..clean()
        };
        assert!(kinds(&test, None).is_empty());
    }

    #[test]
    fn a_filter_whose_pitches_lead_is_not_called_early() {
        let mut tilt = flat();
        for (k, ms) in tilt.delay_ms.iter_mut().enumerate() {
            *ms = -200.0 / (point_hz(k) as f32 + 700.0);
        }
        let mut both = tilt.clone();
        both.delay_ms.iter_mut().for_each(|ms| *ms += 2.0);
        let test = |of: Swept| Readings {
            swept: Some([of.clone(), of]),
            ..clean()
        };
        assert!(kinds(&test(tilt), None).is_empty());
        assert_eq!(kinds(&test(both), None), ["untold-latency"]);
    }

    #[test]
    fn the_music_tells_of_level_of_peaks_and_of_cost() {
        let heard = Heard {
            loudness: [-20.0, -16.5],
            true_peaks: [-3.0, 0.4],
            no_number: 2,
            cost: Cost {
                mean: 0.1,
                worst: 0.9,
            },
            upside_down: true,
        };
        assert_eq!(
            kinds(&Readings::default(), Some(&heard)),
            ["no-number", "cost-spike", "over", "level", "upside-down"]
        );
        let said = &found(&Readings::default(), Some(&heard))[3].said;
        assert!(said.contains("3.5 LU louder"), "{said}");
    }
}
