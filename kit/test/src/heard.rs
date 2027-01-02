//! How much of a change to a sound can be heard, as far as a count can
//! say: the damage a limiter, a clipper or a saturator does, set
//! against what the sound itself hides.
//!
//! A count of power cannot tell a good limiter from a bad one. Plain
//! clipping takes the same decibels off a peak as the best of them
//! and changes less of the sound's power doing it; what differs is
//! where the change lands, and whether the sound is loud enough there,
//! at that pitch and that moment, to cover it. So the change is
//! measured band by band and moment by moment against a threshold
//! worked out from the sound.
//!
//! What counts as the change. Turning a sound up, delaying it, or
//! putting a fixed tone on it is not damage, so the best fixed filter
//! from the sound before to the sound after is found first, pitch by
//! pitch, and only what that filter does not account for is called
//! new. The sound as the filter gives it is the masker.
//!
//! The threshold is the plain kind the codecs' measures use (the
//! noise to mask ratio in ITU-R BS.1387): each band's power spread to
//! its neighbours, further upward than down, less a margin, and kept
//! from falling faster than the ear recovers. Its numbers are round
//! ones from memory, not fitted to any listening test; it orders
//! changes, it does not grade them, and what it says of two changes
//! of unlike kinds only listening can confirm. Levels are not known
//! in sound pressure, so the quietest the ear can hear is taken as a
//! fixed floor far under full scale.
//!
//! It has been held to one measure that was fitted to listeners, HAAQI,
//! on six hundred damaged sounds (`docs/limiter.md`, "Held to a
//! leader's measure"). `loudness` came of that, and goes with it best.
//!
//! It is a tool for tests: it makes room as it goes.

use std::f64::consts::PI;

/// What was heard of a change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heard {
    /// What is new over what would hide it, in dB: the mean over
    /// time of the mean over the bands. Nought is at the threshold;
    /// well under it is not heard.
    pub over_mask_db: f64,
    /// The share of the time some band's new part stands 1.5 dB or
    /// more over its threshold.
    pub disturbed: f64,
    /// What is new, as dB of the sound after: the plain count.
    pub new_db: f64,
    /// How much more of the bands that stand by is new when the
    /// sound is loud than when it is quiet, in dB.
    /// The loud times are the tenth of the time the sound has most
    /// power and the quiet times the half it has least; the bands
    /// that stand by are the ones that hold the least of it when
    /// loud, a fifth of that power between them, each counting for
    /// as much of the sound as it holds. A clip the bass drives
    /// puts what is new into the voice each time the bass peaks:
    /// that is carried. The same clip of the bass alone is not, and
    /// nor is anything that is there all the time.
    pub carried_db: f64,
    /// How much of the loudness is damage: in each moment, how loud
    /// what is new is over what hides it, against how loud the sound
    /// is, both added up over the bands as the ear adds loudness and
    /// not as power adds. Nought is none. Of the first five it is the one
    /// that goes best with a measure fitted to listeners
    /// (`docs/limiter.md`, "Held to a leader's measure").
    pub loudness: f64,
    /// The same in dB, with its numbers fitted to what people said: 26
    /// listeners' scores of 30 pieces, each damaged in several ways
    /// (`docs/limiter.md`, "Held to people"). It is for putting
    /// versions of one piece in order, the kinds of damage a coder
    /// does above all. Across pieces it says little, as `loudness`
    /// does.
    pub panel_db: f64,
}

// What a figure of loudness goes by: how a band's power reaches its
// neighbours below and above, and how far under that what is new is
// just heard, as shares of power; the quietest that counts, full scale
// as one; and how loudness grows with the power of what is new, and of
// the sound.
struct Hides {
    down: f64,
    up: f64,
    margin: f64,
    floor: f64,
    grows: f64,
    own_grows: f64,
}

// Fitted to people, and then made round: 30 dB down a band and 15 up, a
// margin of 5, a floor 100 dB under full scale, and a loudness that
// grows more slowly than one band's alone does.
const PANEL: Hides = Hides {
    down: 1e-3,
    up: 0.031_622_776_601_683_79,
    margin: 0.316_227_766_016_837_94,
    floor: 1e-10,
    grows: 0.1,
    own_grows: 0.06,
};

// What reaches each band from every band.
fn reaches(sound: &[f64], down: f64, up: f64) -> Vec<f64> {
    let mut mask = vec![0.0f64; sound.len()];
    let mut reach = 0.0;
    for (mask, sound) in mask.iter_mut().zip(sound) {
        reach = reach * up + sound;
        *mask += reach;
    }
    reach = 0.0;
    for (mask, sound) in mask.iter_mut().zip(sound).rev() {
        *mask += reach;
        reach = (reach + sound) * down;
    }
    mask
}

// How loudness grows with power well over the threshold, in one of the
// ear's bands (Zwicker and Fastl, `Psychoacoustics`): twice as loud for
// ten decibels when the bands are added up.
const GROWS: f64 = 0.23;

// The loudness of `power`, in thresholds.
fn loudness_of(power: f64, grows: f64) -> f64 {
    (1.0 + power).powf(grows) - 1.0
}

fn fft(re: &mut [f64], im: &mut [f64], back: bool) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let turn = if back { 2.0 } else { -2.0 } * PI / len as f64;
        let (step_re, step_im) = (turn.cos(), turn.sin());
        for start in (0..n).step_by(len) {
            let (mut w_re, mut w_im) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (t_re, t_im) = (re[b] * w_re - im[b] * w_im, re[b] * w_im + im[b] * w_re);
                re[b] = re[a] - t_re;
                im[b] = im[a] - t_im;
                re[a] += t_re;
                im[a] += t_im;
                (w_re, w_im) = (
                    w_re * step_re - w_im * step_im,
                    w_re * step_im + w_im * step_re,
                );
            }
        }
        len <<= 1;
    }
}

fn hann(size: usize) -> Vec<f64> {
    (0..size)
        .map(|n| 0.5 - 0.5 * (2.0 * PI * n as f64 / size as f64).cos())
        .collect()
}

// One frame of a sound by a window, as bins.
fn frame(sound: &[f32], at: usize, window: &[f64], re: &mut [f64], im: &mut [f64]) {
    for (n, w) in window.iter().enumerate() {
        re[n] = sound.get(at + n).copied().unwrap_or(0.0) as f64 * w;
        im[n] = 0.0;
    }
    fft(re, im, false);
}

// The sound after, as the best fixed filter makes it of the sound
// before, and what that leaves: the masker and what is new.
// How many samples the sound after is behind the sound before, up to
// a twentieth of a second either way: where the two go together best.
pub(crate) fn lateness(rate: f32, before: &[f32], after: &[f32]) -> isize {
    let n = before.len().min(after.len());
    let size = (2 * n).next_power_of_two();
    let (mut x_re, mut x_im) = (vec![0.0; size], vec![0.0; size]);
    let (mut y_re, mut y_im) = (vec![0.0; size], vec![0.0; size]);
    for i in 0..n {
        x_re[i] = before[i] as f64;
        y_re[i] = after[i] as f64;
    }
    fft(&mut x_re, &mut x_im, false);
    fft(&mut y_re, &mut y_im, false);
    for k in 0..size {
        let (re, im) = (
            y_re[k] * x_re[k] + y_im[k] * x_im[k],
            y_im[k] * x_re[k] - y_re[k] * x_im[k],
        );
        x_re[k] = re;
        x_im[k] = im;
    }
    fft(&mut x_re, &mut x_im, true);
    let reach = (rate as f64 * 0.05) as isize;
    (-reach..=reach)
        .max_by(|a, b| {
            let at = |lag: isize| x_re[lag.rem_euclid(size as isize) as usize].abs();
            at(*a).total_cmp(&at(*b))
        })
        .unwrap_or(0)
}

pub(crate) fn parted(rate: f32, before: &[f32], after: &[f32]) -> (Vec<f32>, Vec<f32>) {
    // The two are lined up first, so the filter has only what a
    // filter does left to account for.
    let late = lateness(rate, before, after);
    let (before, after) = if late >= 0 {
        (before, &after[(late as usize).min(after.len())..])
    } else {
        (&before[((-late) as usize).min(before.len())..], after)
    };
    let n = before.len().min(after.len());
    // Frames as long as leave thirty or so to fit the filter on, up
    // to a second and a third: the longer the frame, the more nearly
    // a filter with a delay of its own is one number a pitch.
    let most = ((rate as f64 * 1.4) as usize).next_power_of_two();
    let size = ((n / 32).next_power_of_two() / 2).clamp(4096, most);
    // Silence ahead of both, so the first samples lie under as many
    // frames as the rest.
    let ahead = |sound: &[f32]| -> Vec<f32> { [vec![0.0; size].as_slice(), &sound[..n]].concat() };
    let (before, after) = (&ahead(before), &ahead(after));
    let n = before.len();
    let (hop, bins) = (size / 4, size / 2 + 1);
    let window = hann(size);
    let (mut x_re, mut x_im) = (vec![0.0; size], vec![0.0; size]);
    let (mut y_re, mut y_im) = (vec![0.0; size], vec![0.0; size]);
    let (mut with_re, mut with_im, mut strong) =
        (vec![0.0; bins], vec![0.0; bins], vec![0.0; bins]);
    let starts: Vec<usize> = (0..n).step_by(hop).collect();
    for at in &starts {
        frame(before, *at, &window, &mut x_re, &mut x_im);
        frame(after, *at, &window, &mut y_re, &mut y_im);
        for k in 0..bins {
            with_re[k] += y_re[k] * x_re[k] + y_im[k] * x_im[k];
            with_im[k] += y_im[k] * x_re[k] - y_re[k] * x_im[k];
            strong[k] += x_re[k] * x_re[k] + x_im[k] * x_im[k];
        }
    }
    let most = strong.iter().fold(0.0f64, |most, x| most.max(*x));
    let (mut masker, mut weight) = (vec![0.0f64; n + size], vec![0.0f64; n + size]);
    for at in &starts {
        frame(before, *at, &window, &mut x_re, &mut x_im);
        for k in 0..bins {
            // Where the sound before has next to nothing, the filter
            // is not known and is taken as nothing.
            let under = strong[k] + 1e-12 * most + 1e-300;
            let (h_re, h_im) = (with_re[k] / under, with_im[k] / under);
            let (re, im) = (
                x_re[k] * h_re - x_im[k] * h_im,
                x_re[k] * h_im + x_im[k] * h_re,
            );
            x_re[k] = re;
            x_im[k] = im;
            if k > 0 && k < size / 2 {
                x_re[size - k] = re;
                x_im[size - k] = -im;
            }
        }
        fft(&mut x_re, &mut x_im, true);
        for i in 0..size {
            masker[at + i] += x_re[i] / size as f64 * window[i];
            weight[at + i] += window[i] * window[i];
        }
    }
    let masker: Vec<f32> = (size..n)
        .map(|i| (masker[i] / weight[i].max(1e-9)) as f32)
        .collect();
    let new: Vec<f32> = (size..n).map(|i| after[i] - masker[i - size]).collect();
    (masker, new)
}

// The bands: one of the ear's own widths each, from 30 Hz up.
fn band_edges(rate: f32, size: usize) -> Vec<usize> {
    let erbs = |hz: f64| 21.4 * (4.37 * hz / 1000.0 + 1.0).log10();
    let hz_of = |e: f64| (10f64.powf(e / 21.4) - 1.0) * 1000.0 / 4.37;
    let top = (rate as f64 / 2.0).min(18_000.0);
    let (from, to) = (erbs(30.0), erbs(top));
    let count = (to - from).floor() as usize;
    let mut edges: Vec<usize> = (0..=count)
        .map(|b| (hz_of(from + b as f64) * size as f64 / rate as f64).round() as usize)
        .collect();
    // No band without a bin of its own.
    for b in 1..edges.len() {
        edges[b] = edges[b].max(edges[b - 1] + 1);
    }
    edges
}

/// How much of the change from `before` to `after` can be heard.
pub fn heard(rate: f32, before: &[f32], after: &[f32]) -> Heard {
    let (masker, new) = parted(rate, before, after);
    let n = masker.len();
    // Frames of a fiftieth of a second, half laid over each other.
    let size = ((rate as f64 * 0.021) as usize).next_power_of_two();
    let hop = size / 2;
    let window = hann(size);
    let edges = band_edges(rate, size);
    let bands = edges.len() - 1;
    // How a band's power reaches its neighbours: 25 dB down for each
    // band below it, 10 for each above. And the margin under that at
    // which something new is just heard.
    let (down, up, margin) = (10f64.powf(-2.5), 10f64.powf(-1.0), 10f64.powf(-1.0));
    // The threshold falls by no more than this from frame to frame:
    // to a tenth in 30 ms.
    let lets_go = 10f64.powf(-(hop as f64 / rate as f64) / 0.03);
    // The quietest that counts, for one band of one frame, with full
    // scale as one: 80 dB under a full-scale tone, which is about
    // the quietest the ear hears if full scale is played very loud.
    let floor = 1e-8 * (size as f64 / 4.0).powi(2);
    let quiet = PANEL.floor * (size as f64 / 4.0).powi(2);
    let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
    let (mut held, mut sum, mut frames, mut disturbed) = (vec![0.0f64; bands], 0.0, 0usize, 0usize);
    let (mut loudness, mut panel) = (0.0, 0.0);
    let mut panel_held = vec![0.0f64; bands];
    let powers = |re: &[f64], im: &[f64]| -> Vec<f64> {
        (0..bands)
            .map(|b| {
                (edges[b]..edges[b + 1])
                    .map(|k| re[k] * re[k] + im[k] * im[k])
                    .sum()
            })
            .collect()
    };
    // Each counted frame's bands, kept for what is carried.
    let mut kept: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
    let (mut total_new, mut total) = (0.0f64, 0.0f64);
    for i in 0..n {
        total_new += (new[i] as f64).powi(2);
        total += (masker[i] as f64 + new[i] as f64).powi(2);
    }
    let mut at = 0;
    while at + size <= n {
        frame(&masker, at, &window, &mut re, &mut im);
        let sound = powers(&re, &im);
        frame(&new, at, &window, &mut re, &mut im);
        let added = powers(&re, &im);
        // Each band's threshold: what reaches it from every band.
        let mask = reaches(&sound, down, up);
        let (mut over, mut worst, mut loud) = (0.0, 0.0f64, 0.0);
        for b in 0..bands {
            held[b] = (mask[b] * margin).max(held[b] * lets_go);
            let ratio = added[b] / (held[b] + floor);
            over += ratio / bands as f64;
            worst = worst.max(ratio);
            loud += loudness_of(ratio, GROWS);
        }
        let hidden = reaches(&sound, PANEL.down, PANEL.up);
        let mut heard_by_all = 0.0;
        for b in 0..bands {
            panel_held[b] = (hidden[b] * PANEL.margin).max(panel_held[b] * lets_go);
            heard_by_all += loudness_of(added[b] / (panel_held[b] + quiet), PANEL.grows);
        }
        // Only where there is something to hear at all.
        if sound.iter().sum::<f64>() > 100.0 * floor {
            sum += over;
            let own: f64 = sound.iter().map(|s| loudness_of(s / floor, GROWS)).sum();
            loudness += loud / (own + 1.0);
            let own: f64 = sound
                .iter()
                .map(|s| loudness_of(s / quiet, PANEL.own_grows))
                .sum();
            panel += heard_by_all / (own + 1.0);
            frames += 1;
            if worst >= 10f64.powf(0.15) {
                disturbed += 1;
            }
            kept.push((sound, added));
        }
        at += hop;
    }
    let frames = frames.max(1) as f64;
    Heard {
        over_mask_db: 10.0 * (sum / frames).max(1e-30).log10(),
        disturbed: disturbed as f64 / frames,
        new_db: 10.0 * (total_new / total.max(1e-300)).max(1e-30).log10(),
        carried_db: carried(&kept, bands),
        loudness: loudness / frames,
        panel_db: 10.0 * (panel / frames + 1e-9).log10(),
    }
}

// How much more of the bands that stand by is new in the loud frames
// than in the quiet ones: see `Heard::carried_db`. Each frame is its
// bands' power and the power of what is new in each.
fn carried(frames: &[(Vec<f64>, Vec<f64>)], bands: usize) -> f64 {
    if frames.len() < 20 {
        return 0.0;
    }
    // The loud frames: the tenth with the most power.
    let power = |frame: &(Vec<f64>, Vec<f64>)| frame.0.iter().sum::<f64>();
    let mut order: Vec<usize> = (0..frames.len()).collect();
    order.sort_by(|a, b| power(&frames[*b]).total_cmp(&power(&frames[*a])));
    let loud = &order[..frames.len() / 10];
    // And the quiet ones: the half with the least.
    let mut is_quiet = vec![false; frames.len()];
    for at in &order[frames.len() / 2..] {
        is_quiet[*at] = true;
    }
    let mut is_loud = vec![false; frames.len()];
    let mut makes = vec![0.0f64; bands];
    for at in loud {
        is_loud[*at] = true;
        for (b, makes) in makes.iter_mut().enumerate() {
            *makes += frames[*at].0[b];
        }
    }
    // The bands that stand by: from the one that holds least of
    // the loud frames up, until they hold a fifth between them.
    let all: f64 = makes.iter().sum();
    let mut by_least: Vec<usize> = (0..bands).collect();
    by_least.sort_by(|a, b| makes[*a].total_cmp(&makes[*b]));
    let mut stands_by = vec![false; bands];
    let mut so_far = 0.0;
    for b in by_least {
        if so_far + makes[b] > 0.2 * all {
            break;
        }
        so_far += makes[b];
        stands_by[b] = true;
    }
    // What is new in each of them, as a share of what the band
    // holds, loud and quiet. Each band counts for as much as it
    // holds when the sound is quiet: that is what is there to be
    // spoiled. A band that is empty but for what the loud sound
    // spills into it has nothing of its own, and a clipped bass
    // note's overtones landing there are the bass's business.
    let mut share = [0.0f64; 2];
    let mut weight = 0.0;
    for b in (0..bands).filter(|b| stands_by[*b]) {
        let mut sums = [[0.0f64; 2]; 2];
        for (at, frame) in frames.iter().enumerate() {
            if is_loud[at] || is_quiet[at] {
                sums[is_loud[at] as usize][0] += frame.1[b];
                sums[is_loud[at] as usize][1] += frame.0[b];
            }
        }
        let own = sums[0][1];
        weight += own;
        for which in 0..2 {
            // Never more than the whole band.
            let of_it = (sums[which][0] / sums[which][1].max(1e-300)).min(1.0);
            share[which] += own * of_it;
        }
    }
    let share = share.map(|of| of / weight.max(1e-300));
    // What is new 30 dB under a band's own sound is not counted, so
    // next to nothing over next to nothing is nothing.
    10.0 * ((UNCOUNTED + share[1]) / (UNCOUNTED + share[0])).log10()
}

// The share of a band under which what is new in it is not counted
// as carried: 30 dB under the band's own sound.
const UNCOUNTED: f64 = 1e-3;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signals::sine;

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
