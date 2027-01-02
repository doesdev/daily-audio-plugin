//! How much of a change can be heard: the kit's own measure
//! (`kit_dsp::heard`), held here to made sounds, to recordings and to
//! what people said of them.

pub use kit_dsp::heard::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signals::sine;
    use std::f64::consts::PI;

    const RATE: f32 = 48_000.0;

    fn sum(parts: &[Vec<f32>]) -> Vec<f32> {
        (0..parts[0].len())
            .map(|i| parts.iter().map(|p| p[i]).sum())
            .collect()
    }

    // A narrow band of noise round a pitch: thirty tones near it,
    // each at its own odd pitch and start.
    fn narrow(hz: f32, gain: f32) -> Vec<f32> {
        let parts: Vec<Vec<f32>> = (0..30)
            .map(|i| {
                let off = 1.0 + 0.1 * ((i as f32 * 0.6180339).fract() - 0.5);
                let mut tone = sine(RATE, 2.0, hz * off, gain / 30f32.sqrt());
                tone.rotate_left(i * 131);
                tone
            })
            .collect();
        sum(&parts)
    }

    fn music() -> Vec<f32> {
        sum(&[
            sine(RATE, 2.0, 110.0, 0.6),
            sine(RATE, 2.0, 440.0, 0.2),
            sine(RATE, 2.0, 3000.0, 0.05),
        ])
    }

    #[test]
    fn a_tone_that_moved_for_good_is_told_and_is_no_damage() {
        let sound = music();
        let bright = sum(&[
            sine(RATE, 2.0, 110.0, 0.6),
            sine(RATE, 2.0, 440.0, 0.2),
            sine(RATE, 2.0, 3000.0, 0.1),
        ]);
        let (same, moved) = (heard(RATE, &sound, &sound), heard(RATE, &sound, &bright));
        assert!(same.tone_db < 0.01, "{same:?}");
        assert!((moved.tone_db - 6.0).abs() < 0.2, "{moved:?}");
        assert!(moved.loudness < 1e-3, "{moved:?}");
        // Louder as a whole is no tone at all.
        let loud: Vec<f32> = sound.iter().map(|x| 0.5 * x).collect();
        assert!(heard(RATE, &sound, &loud).tone_db < 0.01);
    }

    #[test]
    fn nothing_changed_is_nothing_heard() {
        let sound = music();
        let got = heard(RATE, &sound, &sound);
        assert!(got.over_mask_db <= -45.0, "{got:?}");
        assert_eq!(got.disturbed, 0.0);
        assert!(got.loudness < 1e-4, "{got:?}");
    }

    #[test]
    fn a_gain_a_delay_and_a_tone_are_not_damage() {
        let sound = music();
        // Half as loud, 37 samples late, and duller.
        let mut low = 0.0f32;
        let after: Vec<f32> = (0..sound.len())
            .map(|i| {
                let x = if i >= 37 { 0.5 * sound[i - 37] } else { 0.0 };
                low += 0.3 * (x - low);
                low
            })
            .collect();
        let got = heard(RATE, &sound, &after);
        assert!(got.over_mask_db <= -22.0, "{got:?}");
        assert!(got.disturbed <= 0.02, "{got:?}");
    }

    #[test]
    fn noise_at_a_tones_own_pitch_is_heard_less_than_the_same_noise_far_from_it() {
        let tone = sine(RATE, 2.0, 1000.0, 0.5);
        let near = heard(RATE, &tone, &sum(&[tone.clone(), narrow(1000.0, 0.016)]));
        let far = heard(RATE, &tone, &sum(&[tone.clone(), narrow(6000.0, 0.016)]));
        // The plain count cannot tell them apart.
        assert!((near.new_db - far.new_db).abs() < 1.0, "{near:?} {far:?}");
        assert!(
            far.over_mask_db >= near.over_mask_db + 15.0,
            "{near:?} {far:?}"
        );
    }

    // What is heard of a recording's changes, where there is one to
    // hand: one side at 48 kHz as 32 bit floats, the sound before in
    // the file `HEARD_BEFORE` names and each sound after in one of
    // the files `HEARD_AFTER` names, with commas between.
    // `HEARD_BEFORE=a.f32 HEARD_AFTER=b.f32,c.f32 cargo test --release -p kit-test what_is_heard_of_a_recording -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_is_heard_of_a_recording() {
        let read = |path: &str| -> Vec<f32> {
            std::fs::read(path)
                .unwrap_or_default()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect()
        };
        let (Ok(before), Ok(after)) = (std::env::var("HEARD_BEFORE"), std::env::var("HEARD_AFTER"))
        else {
            println!("no recording: set HEARD_BEFORE and HEARD_AFTER");
            return;
        };
        let before = read(&before);
        println!(
            "each: over the mask (dB), share of the time disturbed, what is new (dB), how much more of the bands standing by is new when the sound is loud (dB), how much of the loudness is damage, and the same as people have it (dB)"
        );
        for path in after.split(',') {
            let got = heard(RATE, &before, &read(path));
            println!(
                "  {path}: {:.1}, {:.0}%, {:.1}, {:.1}, {:.4}, panel {:.2}",
                got.over_mask_db,
                100.0 * got.disturbed,
                got.new_db,
                got.carried_db,
                got.loudness,
                got.panel_db
            );
        }
    }

    // The owner's ear, 8 December, on his own mix clipped plainly
    // and by the chain he uses: the plain clip is much the harsher,
    // and its distortion carries across bands, the bass pushing
    // distorting the voice. The other three figures had the plain
    // clip the cleaner. This one is what he heard.
    #[test]
    fn a_clip_the_bass_drives_carries_into_the_voice_and_a_clip_of_the_bass_alone_does_not() {
        let n = (4.0 * RATE) as usize;
        // A low drum struck twice a second, dying away in a few
        // hundredths of a second, and a quiet voice of two notes
        // held over it.
        let bass: Vec<f32> = (0..n)
            .map(|i| {
                let t = (i % 24_000) as f64 / RATE as f64;
                (0.95 * (-t / 0.04).exp() * (2.0 * PI * 60.0 * t).sin()) as f32
            })
            .collect();
        let voice = sum(&[
            sine(RATE, 4.0, 1_000.0, 0.08),
            sine(RATE, 4.0, 1_370.0, 0.06),
        ]);
        let sound: Vec<f32> = (0..n).map(|i| bass[i] + voice[i]).collect();
        let whole: Vec<f32> = sound.iter().map(|x| x.clamp(-0.8, 0.8)).collect();
        let apart: Vec<f32> = (0..n)
            .map(|i| bass[i].clamp(-0.75, 0.75) + voice[i])
            .collect();
        let (whole, apart) = (heard(RATE, &sound, &whole), heard(RATE, &sound, &apart));
        // 10.1 dB and 0.3.
        assert!(whole.carried_db >= 8.0, "{whole:?}");
        assert!(apart.carried_db <= 2.0, "{apart:?}");
    }

    #[test]
    fn nothing_changed_and_a_change_that_is_the_same_all_the_time_carry_nothing() {
        let sound = music();
        assert!(heard(RATE, &sound, &sound).carried_db.abs() <= 0.1);
        // Hiss added all the time is new, and no more so when the
        // sound is loud.
        let mut state = 9u64;
        let hissed: Vec<f32> = sound
            .iter()
            .map(|x| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                x + 0.01 * ((state >> 40) as f32 / (1u64 << 23) as f32 - 1.0)
            })
            .collect();
        let got = heard(RATE, &sound, &hissed);
        assert!(got.carried_db.abs() <= 3.0, "{got:?}");
    }

    #[test]
    fn the_harder_a_sound_is_clipped_the_more_is_heard() {
        let sound = music();
        let scores: Vec<f64> = [0.8f32, 0.6, 0.4, 0.2]
            .iter()
            .map(|at| {
                let after: Vec<f32> = sound.iter().map(|x| x.clamp(-at, *at)).collect();
                heard(RATE, &sound, &after).over_mask_db
            })
            .collect();
        for pair in scores.windows(2) {
            assert!(pair[1] > pair[0] + 1.0, "{scores:?}");
        }
    }

    // Six kinds of damage, four grades of each, to a made mix and to a
    // sung phrase: what the leader's measure is held against below.
    fn graded() -> Vec<(String, Vec<f32>, Vec<f32>)> {
        let mix = crate::signals::made_mix(RATE, 4.0);
        let sung: Vec<f32> = crate::signals::sung(RATE);
        let level = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        type Does = fn(&[f32], usize) -> Vec<f32>;
        let peak = |x: &[f32]| x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let kinds: [(&str, Does); 6] = [
            ("clip", |x, g| {
                let at = [0.7, 0.5, 0.32, 0.18][g];
                x.iter().map(|v| v.clamp(-at, at)).collect()
            }),
            ("bend", |x, g| {
                let by = [1.0, 2.0, 4.0, 8.0][g];
                x.iter().map(|v| (v * by).tanh() / by).collect()
            }),
            ("coarse", |x, g| {
                let steps = [2048.0, 512.0, 128.0, 32.0][g];
                x.iter().map(|v| (v * steps).round() / steps).collect()
            }),
            ("hiss", |x, g| {
                let (mut next, by) = (crate::signals::noise(7), [1e-3, 4e-3, 0.016, 0.064][g]);
                x.iter().map(|v| v + by * next()).collect()
            }),
            ("hum", |x, g| {
                let by = [1e-3, 4e-3, 0.016, 0.064][g];
                let hum = |i: usize, h: f32| {
                    (std::f32::consts::TAU * 50.0 * h * i as f32 / RATE + h).sin() / h
                };
                let all = |i| (1..12).map(|h| hum(i, h as f32)).sum::<f32>();
                (0..x.len()).map(|i| x[i] + by * all(i)).collect()
            }),
            ("drops", |x, g| {
                let every = [48_000, 24_000, 12_000, 6_000][g];
                let gone = |i: usize| (i + 9_000) % every < 480;
                (0..x.len())
                    .map(|i| if gone(i) { 0.0 } else { x[i] })
                    .collect()
            }),
        ];
        let mut all = Vec::new();
        for (piece, sound) in [("mix", mix), ("sung", sung)] {
            let by = 0.8 / peak(&sound);
            let sound: Vec<f32> = sound.iter().map(|v| v * by).collect();
            assert!(level(&sound) > 0.02, "{piece}");
            for (kind, does) in kinds {
                for grade in 0..4 {
                    let after = does(&sound, grade);
                    all.push((format!("{piece}-{kind}-{grade}"), sound.clone(), after));
                }
            }
        }
        all
    }

    // What HAAQI's nonlinear part (Kates and Arehart, 2016; its authors'
    // measure as pyclarity 0.9.0 has it, for a listener with no loss of
    // hearing, full scale at 100 dB) took off each of `graded`: nought
    // for no damage. It was fitted to listeners and ours was not.
    #[rustfmt::skip]
    const LEADER: [(&str, [f64; 4]); 12] = [
        ("mix-clip", [0.071, 0.133, 0.691, 0.862]),
        ("mix-bend", [0.260, 0.505, 0.735, 0.849]),
        ("mix-coarse", [0.095, 0.286, 0.566, 0.763]),
        ("mix-hiss", [0.166, 0.430, 0.663, 0.805]),
        ("mix-hum", [0.167, 0.323, 0.425, 0.499]),
        ("mix-drops", [0.333, 0.466, 0.650, 0.722]),
        ("sung-clip", [0.227, 0.304, 0.567, 0.641]),
        ("sung-bend", [0.138, 0.345, 0.515, 0.634]),
        ("sung-coarse", [0.043, 0.095, 0.408, 0.484]),
        ("sung-hiss", [0.053, 0.181, 0.434, 0.617]),
        ("sung-hum", [0.142, 0.306, 0.472, 0.583]),
        ("sung-drops", [0.154, 0.228, 0.346, 0.464]),
    ];

    // How far two lists go up together, by rank: one for wholly.
    fn together(a: &[f64], b: &[f64]) -> f64 {
        let ranks = |x: &[f64]| -> Vec<f64> {
            let under = |v: f64| x.iter().filter(|w| **w < v).count() as f64;
            let same = |v: f64| x.iter().filter(|w| **w == v).count() as f64;
            x.iter().map(|v| under(*v) + same(*v) / 2.0).collect()
        };
        let (a, b, n) = (ranks(a), ranks(b), a.len() as f64);
        let mean = n / 2.0;
        let with = |a: &[f64], b: &[f64]| -> f64 {
            a.iter().zip(b).map(|(a, b)| (a - mean) * (b - mean)).sum()
        };
        with(&a, &b) / (with(&a, &a) * with(&b, &b)).sqrt()
    }

    #[test]
    fn damage_of_six_kinds_is_put_in_the_order_a_measure_fitted_to_listeners_has_it() {
        let got: Vec<(f64, Heard)> = graded()
            .iter()
            .map(|(name, before, after)| {
                let (kind, grade) = name.rsplit_once('-').expect("a grade");
                let row = LEADER.iter().find(|(k, _)| *k == kind).expect("a row");
                let grade: usize = grade.parse().expect("a number");
                (row.1[grade], heard(RATE, before, after))
            })
            .collect();
        let as_it = |of: fn(&Heard) -> f64, part: &[(f64, Heard)]| {
            let (theirs, ours): (Vec<f64>, Vec<f64>) =
                part.iter().map(|(a, b)| (*a, of(b))).unzip();
            together(&theirs, &ours)
        };
        // 0.77 of both, 0.92 of the mix and 0.81 of the sung phrase.
        let (loud, plain) = (as_it(|h| h.loudness, &got), as_it(|h| h.new_db, &got));
        assert!(loud >= 0.72 && loud > plain, "{loud:.3}, plain {plain:.3}");
        for part in got.chunks(24) {
            let loud = as_it(|h| h.loudness, part);
            assert!(loud >= 0.77, "{loud:.3}");
        }
        // And each kind reads higher the harder it is done.
        for kind in got.chunks(4) {
            let up = kind.windows(2).all(|w| w[1].1.loudness > w[0].1.loudness);
            assert!(up, "{kind:?}");
            let up = kind.windows(2).all(|w| w[1].1.panel_db > w[0].1.panel_db);
            assert!(up, "{kind:?}");
        }
        let panel = as_it(|h| h.panel_db, &got);
        println!("panel {panel:.3}, loudness {loud:.3}");
        assert!(panel >= 0.72, "{panel:.3}");
    }

    // How far what people said of many damaged sounds goes with what is
    // heard of them, kind of damage by kind, as the set's own authors
    // put measures in order. `PEOPLE` is a list, a sound to a line with
    // tabs between: the kind, the piece, the version, people's mean
    // score, the rate, and the sound before and after, one side each, as
    // raw 32 bit floats. The set is ODAQ, which is not kept here
    // (`docs/limiter.md`, "Held to people").
    // `PEOPLE=list cargo test --release -p kit-test what_people_said -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_people_said_goes_with_what_is_heard() {
        let Ok(list) = std::env::var("PEOPLE") else {
            println!("no list: set PEOPLE");
            return;
        };
        let list = std::fs::read_to_string(list).expect("the list");
        let lines: Vec<Vec<&str>> = list.lines().map(|l| l.split('\t').collect()).collect();
        let read = |path: &str| -> Vec<f32> {
            let bytes = std::fs::read(path).unwrap_or_else(|ex| panic!("{path}: {ex}"));
            let (four, _) = bytes.as_chunks::<4>();
            four.iter().map(|b| f32::from_le_bytes(*b)).collect()
        };
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get() / 2);
        let each = lines.len().div_ceil(workers.max(1));
        let got: Vec<Heard> = std::thread::scope(|all| {
            let parts: Vec<_> = lines
                .chunks(each)
                .map(|part| {
                    all.spawn(move || {
                        let one = |l: &Vec<&str>| {
                            heard(l[4].parse().expect("a rate"), &read(l[5]), &read(l[6]))
                        };
                        part.iter().map(one).collect::<Vec<_>>()
                    })
                })
                .collect();
            let done = parts.into_iter().map(|part| part.join().expect("heard"));
            done.flatten().collect()
        });
        // Each version's sides together, by kind.
        type Of = fn(&Heard) -> f64;
        let figures: [(&str, Of, f64); 3] = [
            ("plain count", |h| h.new_db, 0.0),
            ("loudness", |h| h.loudness.max(1e-9).log10(), 0.78),
            ("panel", |h| h.panel_db, 0.87),
        ];
        for (name, of, least) in figures {
            let mut kinds = std::collections::BTreeMap::<&str, Vec<(f64, f64)>>::new();
            let mut versions = std::collections::BTreeMap::<[&str; 3], (f64, Vec<f64>)>::new();
            for (l, h) in lines.iter().zip(&got) {
                let score = l[3].parse().expect("a score");
                let version = versions
                    .entry([l[0], l[1], l[2]])
                    .or_insert((score, vec![]));
                version.1.push(of(h));
            }
            for (key, (score, sides)) in &versions {
                let mean = sides.iter().sum::<f64>() / sides.len() as f64;
                kinds.entry(key[0]).or_default().push((*score, mean));
            }
            let goes = |of: &[(f64, f64)]| {
                let n = of.len() as f64;
                let (a, b) = of
                    .iter()
                    .fold((0.0, 0.0), |m, x| (m.0 + x.0 / n, m.1 + x.1 / n));
                let sum =
                    |f: &dyn Fn(f64, f64) -> f64| of.iter().map(|x| f(x.0 - a, x.1 - b)).sum();
                let (with, up, over): (f64, f64, f64) =
                    (sum(&|x, y| x * y), sum(&|x, _| x * x), sum(&|_, y| y * y));
                -with / (up * over).sqrt()
            };
            let each: Vec<f64> = kinds.values().map(|of| goes(of)).collect();
            let all = (each.iter().map(|r| r.atanh()).sum::<f64>() / each.len() as f64).tanh();
            let kinds: Vec<String> = kinds
                .keys()
                .zip(&each)
                .map(|(kind, r)| format!("{kind} {r:.2}"))
                .collect();
            println!("{name}: {all:.3} ({})", kinds.join(", "));
            assert!(all >= least, "{name}: {all:.3}");
        }
    }

    // Not a test of anything: writes `graded` for another measure to
    // read, 32 bit floats at 48 kHz, each sound before as its piece.
    // `GRADED_INTO=dir cargo test --release -p kit-test what_is_graded -- --ignored`
    #[test]
    #[ignore]
    fn what_is_graded_written_down() {
        let Ok(into) = std::env::var("GRADED_INTO") else {
            println!("nowhere to write: set GRADED_INTO");
            return;
        };
        let write = |name: &str, sound: &[f32]| {
            let bytes: Vec<u8> = sound.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(format!("{into}/{name}.f32"), bytes).expect("written");
        };
        for (name, before, after) in graded() {
            write(name.split('-').next().unwrap_or(""), &before);
            write(&name, &after);
        }
    }
}
