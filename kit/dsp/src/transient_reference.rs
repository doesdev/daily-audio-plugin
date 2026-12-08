//! The split to measure the kit's own against: a sound parted into
//! sines, transients and noise with the whole of it in hand, by
//! Fierro and Välimäki's method ("Enhanced Fuzzy Decomposition of
//! Sound Into Sines, Transients, and Noise", JAES 71(7/8), 2023),
//! the best that has been put to a blind test. It is the third step
//! of `docs/transients.md`.
//!
//! It is for the tests only. It works on a whole sound at once, looks
//! as far ahead as behind, and makes room for itself as it goes: none
//! of that belongs on the audio thread.
//!
//! Written from the paper and from the numbers its authors give for
//! their own program (SiTraNo, DAFx20in21): Hann windows of 8192 and
//! 512 samples at 44.1 kHz, a hop of an eighth, medians over 200 ms
//! and 500 Hz. It has not been checked against their code.

use std::f64::consts::PI;

/// The three parts, which sum to the sound.
#[derive(Debug, Clone)]
pub(crate) struct Stn {
    pub sines: Vec<f32>,
    pub transients: Vec<f32>,
    pub noise: Vec<f32>,
}

// The windows at 44.1 and 48 kHz: 185 and 12 ms, near enough.
const LONG: usize = 8192;
const SHORT: usize = 512;
// How long the medians are, along time and along pitch.
const ALONG_TIME_S: f64 = 0.2;
const ALONG_PITCH_HZ: f64 = 500.0;
// Where a bin starts to count and where it counts in full: for the
// sines of the first stage, and the transients of the second.
const SINES: (f64, f64) = (0.7, 0.8);
const TRANSIENTS: (f64, f64) = (0.75, 0.85);

// A transform of a size that is a power of two, in place.
fn transform(re: &mut [f64], im: &mut [f64], back: bool) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if back { 1.0 } else { -1.0 };
    let mut half = 1;
    while half < n {
        for k in 0..half {
            let (sin, cos) = (sign * PI * k as f64 / half as f64).sin_cos();
            for a in (k..n).step_by(2 * half) {
                let b = a + half;
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
    if back {
        for i in 0..n {
            re[i] /= n as f64;
            im[i] /= n as f64;
        }
    }
}

fn window(size: usize) -> Vec<f64> {
    (0..size)
        .map(|n| 0.5 - 0.5 * (2.0 * PI * n as f64 / size as f64).cos())
        .collect()
}

// The spectrum of each frame of a sound, from zero to half the rate:
// real parts and imaginary parts. The sound has a window's length of
// silence put before and after it first.
type Frames = Vec<(Vec<f64>, Vec<f64>)>;

fn frames(sound: &[f64], size: usize, hop: usize) -> Frames {
    let window = window(size);
    let padded: Vec<f64> = std::iter::repeat_n(0.0, size)
        .chain(sound.iter().copied())
        .chain(std::iter::repeat_n(0.0, size))
        .collect();
    (0..=(padded.len() - size) / hop)
        .map(|m| {
            let mut re: Vec<f64> = (0..size).map(|n| padded[m * hop + n] * window[n]).collect();
            let mut im = vec![0.0; size];
            transform(&mut re, &mut im, false);
            re.truncate(size / 2 + 1);
            im.truncate(size / 2 + 1);
            (re, im)
        })
        .collect()
}

// The sound whose frames these are, each bin of each frame first
// taken by its share in `mask`.
fn sound_of(frames: &Frames, mask: &[Vec<f64>], size: usize, hop: usize, n: usize) -> Vec<f64> {
    let window = window(size);
    let long = n + 2 * size;
    let (mut out, mut weight) = (vec![0.0; long], vec![0.0; long]);
    for (m, (half_re, half_im)) in frames.iter().enumerate() {
        let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
        for k in 0..=size / 2 {
            re[k] = half_re[k] * mask[m][k];
            im[k] = half_im[k] * mask[m][k];
            if k > 0 && k < size / 2 {
                re[size - k] = re[k];
                im[size - k] = -im[k];
            }
        }
        transform(&mut re, &mut im, true);
        for i in 0..size {
            out[m * hop + i] += re[i] * window[i];
            weight[m * hop + i] += window[i] * window[i];
        }
    }
    (size..size + n)
        .map(|i| out[i] / weight[i].max(1e-12))
        .collect()
}

fn middle(of: &mut [f64]) -> f64 {
    let at = of.len() / 2;
    *of.select_nth_unstable_by(at, |a, b| a.total_cmp(b)).1
}

// How much of each bin is a sine: what a median along time leaves of
// it, over that and what a median along pitch leaves. A sine lasts
// and is narrow, so time's median keeps it and pitch's does not; a
// transient is brief and wide, and it is the other way about.
fn tonalness(frames: &Frames, along_time: usize, along_pitch: usize) -> Vec<Vec<f64>> {
    let level: Vec<Vec<f64>> = frames
        .iter()
        .map(|(re, im)| re.iter().zip(im).map(|(a, b)| a.hypot(*b)).collect())
        .collect();
    let (count, bins) = (level.len(), level[0].len());
    let (half_time, half_pitch) = (along_time / 2, along_pitch / 2);
    let mut held = Vec::new();
    (0..count)
        .map(|m| {
            (0..bins)
                .map(|k| {
                    held.clear();
                    let frames = m.saturating_sub(half_time)..=(m + half_time).min(count - 1);
                    held.extend(frames.map(|i| level[i][k]));
                    let lasting = middle(&mut held);
                    held.clear();
                    let across = k.saturating_sub(half_pitch)..=(k + half_pitch).min(bins - 1);
                    held.extend(across.map(|i| level[m][i]));
                    let wide = middle(&mut held);
                    if lasting + wide > 0.0 {
                        lasting / (lasting + wide)
                    } else {
                        0.5
                    }
                })
                .collect()
        })
        .collect()
}

// From nothing under `lower` to all over `upper`, by a raised cosine.
fn soft(a: f64, (lower, upper): (f64, f64)) -> f64 {
    if a >= upper {
        1.0
    } else if a >= lower {
        (PI / 2.0 * (a - lower) / (upper - lower)).sin().powi(2)
    } else {
        0.0
    }
}

// One stage: the part of each sound that the first sound's bins say
// is sines (or transients, when `sines` is false), and the rest of
// each. The first sound is the mixture; the others are things in it,
// taken by the mixture's shares.
fn stage(
    sounds: &[Vec<f64>],
    rate: f64,
    size: usize,
    bounds: (f64, f64),
    sines: bool,
) -> Vec<(Vec<f64>, Vec<f64>)> {
    let hop = size / 8;
    let odd = |x: f64| ((x.round() as usize) | 1).max(3);
    let along_time = odd(ALONG_TIME_S * rate / hop as f64);
    let along_pitch = odd(ALONG_PITCH_HZ * size as f64 / rate);
    let mixture = frames(&sounds[0], size, hop);
    let mask: Vec<Vec<f64>> = tonalness(&mixture, along_time, along_pitch)
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|a| soft(if sines { a } else { 1.0 - a }, bounds))
                .collect()
        })
        .collect();
    sounds
        .iter()
        .enumerate()
        .map(|(i, sound)| {
            let own;
            let of = if i == 0 {
                &mixture
            } else {
                own = frames(sound, size, hop);
                &own
            };
            let kept = sound_of(of, &mask, size, hop, sound.len());
            // The rest is the sound less what was kept, so the two
            // sum to it whatever the windows do.
            let rest = sound.iter().zip(&kept).map(|(x, k)| x - k).collect();
            (kept, rest)
        })
        .collect()
}

/// The first sound in three parts, and each of the others (things
/// that are in the first, at the same places) as the first's shares
/// part it.
pub(crate) fn stn(rate: f32, sounds: &[&[f32]]) -> Vec<Stn> {
    let scale = (rate as f64 / 46_000.0).round().max(1.0) as usize;
    let sounds: Vec<Vec<f64>> = sounds
        .iter()
        .map(|s| s.iter().map(|x| *x as f64).collect())
        .collect();
    let first = stage(&sounds, rate as f64, LONG * scale, SINES, true);
    let left: Vec<Vec<f64>> = first.iter().map(|(_, rest)| rest.clone()).collect();
    let second = stage(&left, rate as f64, SHORT * scale, TRANSIENTS, false);
    first
        .into_iter()
        .zip(second)
        .map(|((sines, _), (transients, noise))| Stn {
            sines: sines.iter().map(|x| *x as f32).collect(),
            transients: transients.iter().map(|x| *x as f32).collect(),
            noise: noise.iter().map(|x| *x as f32).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transient::made::*;

    fn energy(sound: &[f32]) -> f64 {
        sound.iter().map(|x| (*x as f64).powi(2)).sum()
    }

    fn db(ratio: f64) -> f64 {
        10.0 * ratio.max(1e-30).log10()
    }

    #[test]
    fn the_three_parts_sum_to_the_sound() {
        let bed = sine(220.0, 0.2, 24_000);
        let snare = hit(2, 1800.0, 30.0, 0.6, 6_000);
        let sound = mixed(&[(&bed, 0), (&snare, 9_000)], 24_000);
        let parts = &stn(RATE, &[&sound])[0];
        for (i, x) in sound.iter().enumerate() {
            let sum = parts.sines[i] as f64 + parts.transients[i] as f64 + parts.noise[i] as f64;
            assert!((sum - *x as f64).abs() < 2e-7, "sample {i}: {sum} for {x}");
        }
    }

    #[test]
    fn a_steady_tone_is_sines() {
        for hz in [110.0, 440.0, 3300.0] {
            let sound = sine(hz, 0.5, 48_000);
            let parts = &stn(RATE, &[&sound])[0];
            // Away from its start and its end.
            let (from, to) = (12_000, 36_000);
            let other: Vec<f32> = (from..to)
                .map(|i| parts.transients[i] + parts.noise[i])
                .collect();
            let came = db(energy(&other) / energy(&sound[from..to]));
            assert!(
                came <= -60.0,
                "{hz} Hz: {came} dB of it is not in the sines"
            );
        }
    }

    #[test]
    fn a_click_is_a_transient() {
        let mut sound = vec![0.0f32; 24_000];
        sound[12_000] = 0.8;
        let parts = &stn(RATE, &[&sound])[0];
        let kept = energy(&parts.transients) / energy(&sound);
        assert!(kept > 0.9, "{kept} of a click is in the transients");
    }

    #[test]
    fn steady_noise_is_mostly_noise() {
        let mut noise = Noise(5);
        let sound: Vec<f32> = (0..48_000).map(|_| 0.3 * noise.next()).collect();
        let parts = &stn(RATE, &[&sound])[0];
        let (from, to) = (12_000, 36_000);
        let all = energy(&sound[from..to]);
        let (as_noise, as_sines, as_transients) = (
            energy(&parts.noise[from..to]) / all,
            energy(&parts.sines[from..to]) / all,
            energy(&parts.transients[from..to]) / all,
        );
        assert!(
            as_noise > as_sines && as_noise > as_transients,
            "noise {as_noise}, sines {as_sines}, transients {as_transients}"
        );
    }

    #[test]
    fn a_thing_followed_through_is_taken_by_the_mixtures_shares() {
        // Two things followed through a mixture of the two sum, part
        // by part, to the mixture's own parts.
        let bed = sine(440.0, 0.25, 24_000);
        let snare = mixed(&[(&hit(2, 1800.0, 30.0, 0.6, 6_000), 9_000)], 24_000);
        let sound: Vec<f32> = bed.iter().zip(&snare).map(|(a, b)| a + b).collect();
        let parts = stn(RATE, &[&sound, &bed, &snare]);
        for i in 0..24_000 {
            let sum = parts[1].transients[i] + parts[2].transients[i];
            assert!((sum - parts[0].transients[i]).abs() < 1e-5, "sample {i}");
            let sum = parts[1].sines[i] + parts[2].sines[i];
            assert!((sum - parts[0].sines[i]).abs() < 1e-5, "sample {i}");
        }
    }
    // How much of `whole` is `part`, between two places: one power
    // over the other, in dB.
    fn share_db(part: &[f32], whole: &[f32], from: usize, to: usize) -> f64 {
        db(energy(&part[from..to]) / energy(&whole[from..to]))
    }

    // How much of `whole` is not in `part`, the same way.
    fn left_db(part: &[f32], whole: &[f32], from: usize, to: usize) -> f64 {
        let off: Vec<f32> = (from..to).map(|i| whole[i] - part[i]).collect();
        db(energy(&off) / energy(&whole[from..to]))
    }

    fn sum(a: &[f32], b: &[f32]) -> Vec<f32> {
        a.iter().zip(b).map(|(a, b)| a + b).collect()
    }

    // What became of a mixture of two things: each one's transients,
    // and each one's transients and noise together.
    fn followed(first: &[f32], second: &[f32]) -> [(Vec<f32>, Vec<f32>); 2] {
        let parts = stn(RATE, &[&sum(first, second), first, second]);
        [1, 2].map(|i| {
            (
                parts[i].transients.clone(),
                sum(&parts[i].transients, &parts[i].noise),
            )
        })
    }

    // Played sound through the reference, as the split's own test of
    // the same name has it.
    // `PLAYED=/dir cargo test --release -p kit-dsp what_the_reference_does_to_played_sound -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_reference_does_to_played_sound() {
        let Some((drums, rest)) = played() else {
            println!("no played sound: set PLAYED");
            return;
        };
        let starts = onsets(&drums);
        println!(
            "each line, as transients alone | as transients and noise: over a hit's first 10 ms, the middle hit of them all: drums left, the rest come (dB); over the whole: left, come"
        );
        for push in [None, Some(6.0), Some(12.0), Some(18.0)] {
            let (drums, rest) = match push {
                Some(db) => pushed(&drums, &rest, db),
                None => (drums.clone(), rest.clone()),
            };
            let [of_rest, of_drums] = followed(&rest, &drums);
            let (from, to) = (12_000, drums.len());
            let mut row = match push {
                Some(db) => format!("  pushed {db} dB:"),
                None => "  as recorded:".to_string(),
            };
            for (kind, (of_rest, of_drums)) in
                [(&of_rest.0, &of_drums.0), (&of_rest.1, &of_drums.1)]
                    .into_iter()
                    .enumerate()
            {
                if let (Ok(dir), None) = (std::env::var("PLAYED_OUT"), push) {
                    for (name, part) in [("rest", of_rest), ("drums", of_drums)] {
                        let bytes: Vec<u8> = part.iter().flat_map(|x| x.to_le_bytes()).collect();
                        let path =
                            std::path::Path::new(&dir).join(format!("ref{kind}_of_{name}.f32"));
                        std::fs::write(path, bytes).ok();
                    }
                }
                let hits: Vec<usize> = starts
                    .iter()
                    .copied()
                    .filter(|at| *at >= from && *at + 480 < to)
                    .collect();
                let mut left: Vec<f64> = hits
                    .iter()
                    .map(|at| left_db(of_drums, &drums, *at, *at + 480))
                    .collect();
                let mut come: Vec<f64> = hits
                    .iter()
                    .map(|at| share_db(of_rest, &rest, *at, *at + 480))
                    .collect();
                row += &format!(
                    " {:.1}, {:.1}; {:.1}, {:.1} |",
                    crate::transient::made::middle(&mut left),
                    crate::transient::made::middle(&mut come),
                    left_db(of_drums, &drums, from, to),
                    share_db(of_rest, &rest, from, to),
                );
            }
            println!("{row}");
        }
    }

    // The same sounds as the split's own table, through the
    // reference: `docs/transients.md` sets the two side by side.
    // `cargo test --release -p kit-dsp what_the_reference_does -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_reference_does() {
        let at = 20_000;
        println!("each line: as transients alone | as transients and noise");
        println!("a click on a 440 Hz tone, 5 ms either side: left of it, tone come with it (dB)");
        let bed = sine(440.0, 0.25, 30_000);
        let mut one = vec![0.0f32; 4];
        one[0] = 0.8;
        for (name, click) in [
            ("a burst at 6 kHz", hit(3, 6000.0, 2.0, 0.6, 2_000)),
            ("a burst at 1.5 kHz", hit(3, 1500.0, 4.0, 1.5, 2_000)),
            ("one sample", one),
        ] {
            let click = lone(&click, at, 30_000);
            let [of_bed, of_click] = followed(&bed, &click);
            let (from, to) = (at - 240, at + 240);
            println!(
                "  {name}: {:.1}, {:.1} | {:.1}, {:.1}",
                left_db(&of_click.0, &click, from, to),
                share_db(&of_bed.0, &bed, from, to),
                left_db(&of_click.1, &click, from, to),
                share_db(&of_bed.1, &bed, from, to),
            );
        }
        println!(
            "a hat 25 dB under a bass note: left of its first 5 ms, of its 30 ms, bass come with it"
        );
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        let [of_bass, of_hat] = followed(&bass, &hat);
        println!(
            "  {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, {:.1}",
            left_db(&of_hat.0, &hat, at, at + 240),
            left_db(&of_hat.0, &hat, at, at + 1_440),
            share_db(&of_bass.0, &bass, at, at + 960),
            left_db(&of_hat.1, &hat, at, at + 240),
            left_db(&of_hat.1, &hat, at, at + 1_440),
            share_db(&of_bass.1, &bass, at, at + 960),
        );
        println!("a kick alone: how much of its power");
        let sound = lone(&kick(0.9, 12_000), 4_800, 24_000);
        let parts = &stn(RATE, &[&sound])[0];
        let all = energy(&sound);
        println!(
            "  {:.2} | {:.2}",
            energy(&parts.transients) / all,
            energy(&sum(&parts.transients, &parts.noise)) / all
        );
        println!("a kick over a bass note at 55 Hz: kick left (first 30 ms), bass come with it");
        let low = sine(55.0, 0.4, 30_000);
        let thud = lone(&kick(0.9, 9_000), at, 30_000);
        let [of_bass, of_kick] = followed(&low, &thud);
        println!(
            "  {:.1}, {:.1} | {:.1}, {:.1}",
            left_db(&of_kick.0, &thud, at, at + 1_440),
            share_db(&of_bass.0, &low, at, at + 1_440),
            left_db(&of_kick.1, &thud, at, at + 1_440),
            share_db(&of_bass.1, &low, at, at + 1_440),
        );
        println!("a note at 1 kHz swelling in over a 220 Hz one: how much of its power");
        for ms in [3.0, 10.0, 30.0, 100.0, 300.0] {
            let n = 48_000;
            let under: Vec<f32> = sine(220.0, 0.2, n);
            let swell: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f64 / RATE as f64;
                    let since = (t - 0.4) * 1000.0;
                    let up = match since {
                        x if x <= 0.0 => 0.0,
                        x if x >= ms => 1.0,
                        x => 0.5 - 0.5 * (PI * x / ms).cos(),
                    };
                    (0.3 * up * (2.0 * PI * 1000.0 * (t - 0.4)).sin()) as f32
                })
                .collect();
            let [_, of_swell] = followed(&under, &swell);
            println!(
                "  over {ms} ms: {:.1} dB | {:.1} dB",
                share_db(&of_swell.0, &swell, 19_200, 43_200),
                share_db(&of_swell.1, &swell, 19_200, 43_200)
            );
        }
        println!("kicks, snares and hats on a chord: the chord come with them;");
        println!("left of each kind's first 10 ms; how true the rest is to the");
        println!("chord and the part to the hits, with what they were before in brackets");
        let (chord, hits, starts) = chord_and_hits();
        let sound = sum(&chord, &hits);
        let [of_chord, of_hits] = followed(&chord, &hits);
        let parts = &stn(RATE, &[&sound])[0];
        let n = sound.len();
        let true_to = |part: &[f32], truth: &[f32]| {
            let off: Vec<f32> = (9_600..n).map(|i| part[i] - truth[i]).collect();
            db(energy(&truth[9_600..n]) / energy(&off))
        };
        for (name, of_chord, of_hits, taken) in [
            (
                "transients",
                &of_chord.0,
                &of_hits.0,
                parts.transients.clone(),
            ),
            (
                "transients and noise",
                &of_chord.1,
                &of_hits.1,
                sum(&parts.transients, &parts.noise),
            ),
        ] {
            let mut left = [0.0f64; 3];
            let mut count = [0.0f64; 3];
            for (k, at) in starts.iter().enumerate() {
                left[k % 3] += left_db(of_hits, &hits, *at, at + 480);
                count[k % 3] += 1.0;
            }
            let rest: Vec<f32> = sound.iter().zip(&taken).map(|(x, t)| x - t).collect();
            println!(
                "  as {name}: {:.1} dB | kick {:.1} snare {:.1} hat {:.1} dB | chord {:.1} ({:.1}) hits {:.1} ({:.1})",
                share_db(of_chord, &chord, 9_600, n),
                left[0] / count[0],
                left[1] / count[1],
                left[2] / count[2],
                true_to(&rest, &chord),
                true_to(&sound, &chord),
                true_to(&taken, &hits),
                true_to(&sound, &hits),
            );
        }
        println!("what the transients hold from 20 to 2 ms ahead of a strike, against their most:");
        for (bed_hz, hz, ms) in [
            (440.0, 6000.0, 2.0),
            (110.0, 1800.0, 30.0),
            (880.0, 300.0, 40.0),
        ] {
            let bed = sine(bed_hz, 0.25, 30_000);
            let strike = hit(5, hz, ms, 1.0, 4_000);
            let level = (0.03 * 4_000.0 / energy(&strike)).sqrt() as f32;
            let strike: Vec<f32> = strike.iter().map(|x| x * level * 4.0).collect();
            let sound = mixed(&[(&bed, 0), (&strike, at)], 30_000);
            let parts = &stn(RATE, &[&sound])[0];
            let most = |from: usize, to: usize| {
                (from..to - 48)
                    .map(|i| energy(&parts.transients[i..i + 48]))
                    .fold(0.0f64, f64::max)
            };
            println!(
                "  a strike at {hz} Hz over {bed_hz}: {:.1} dB",
                db(most(at - 960, at - 96 + 48) / most(at, at + 4_000))
            );
        }
        println!(
            "vibrato at 440 Hz, six times a second, half a semitone either way: how much of it"
        );
        let mut turn = 0.0f64;
        let vibrato: Vec<f32> = (0..96_000)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                turn += 2.0 * PI * 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin())
                    / RATE as f64;
                (0.5 * turn.sin()) as f32
            })
            .collect();
        let parts = &stn(RATE, &[&vibrato])[0];
        println!(
            "  {:.1} dB | {:.1} dB",
            share_db(&parts.transients, &vibrato, 24_000, 72_000),
            share_db(
                &sum(&parts.transients, &parts.noise),
                &vibrato,
                24_000,
                72_000
            )
        );
    }
}
