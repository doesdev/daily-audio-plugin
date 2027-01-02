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
//! It makes room as it goes, so it is for tests, and for a plugin's side
//! off the audio thread.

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
    /// How far the tone moved for good, in dB: the most any of five broad
    /// bands went up or down against the whole. It is no damage, and no
    /// other figure here sees it.
    pub tone_db: f64,
}

// Where those five meet, in Hz.
const BROAD: [f64; 4] = [150.0, 500.0, 2000.0, 6000.0];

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

/// How many samples the sound after is behind the sound before, up to
/// a twentieth of a second either way: where the two go together best.
pub fn lateness(rate: f32, before: &[f32], after: &[f32]) -> isize {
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

/// The sound after, as the best fixed filter makes it of the sound
/// before, and what that leaves: the masker and what is new.
pub fn parted(rate: f32, before: &[f32], after: &[f32]) -> (Vec<f32>, Vec<f32>) {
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
    // What each broad band holds over the whole sound, before and after.
    let mut broad = [[0.0f64; BROAD.len() + 1]; 2];
    for at in (0..(n + 1).saturating_sub(size)).step_by(size) {
        for (sound, broad) in [before, after].iter().zip(&mut broad) {
            frame(sound, at, &window, &mut re, &mut im);
            for k in 1..size / 2 {
                let hz = k as f64 * rate as f64 / size as f64;
                let b = BROAD.iter().filter(|border| hz >= **border).count();
                broad[b] += re[k] * re[k] + im[k] * im[k];
            }
        }
    }
    let [all_before, all_after] = broad.map(|broad| broad.iter().sum::<f64>() + 1e-30);
    let tone_db = broad[0]
        .iter()
        .zip(&broad[1])
        // A band with next to nothing in it has no tone to move.
        .filter(|(before, _)| **before > 1e-5 * all_before)
        .map(|(before, after)| {
            let moved = (after + 1e-30) / before * all_before / all_after;
            (10.0 * moved.log10()).abs()
        })
        .fold(0.0, f64::max);
    Heard {
        over_mask_db: 10.0 * (sum / frames).max(1e-30).log10(),
        disturbed: disturbed as f64 / frames,
        new_db: 10.0 * (total_new / total.max(1e-300)).max(1e-30).log10(),
        carried_db: carried(&kept, bands),
        loudness: loudness / frames,
        panel_db: 10.0 * (panel / frames + 1e-9).log10(),
        tone_db,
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

/// Where the strikes are: where 2 ms of the sound stand 6 dB or more
/// over the 50 ms that ended 5 ms before them, 100 ms apart at the
/// least, the strongest first. All of them, and the loudest quarter
/// of them, by the highest sample in each one's first 10 ms.
pub fn strikes(x: &[f64], rate: f32) -> (Vec<usize>, Vec<usize>) {
    let ms = |t: f32| (rate * t / 1000.0) as usize;
    let sums: Vec<f64> = std::iter::once(0.0)
        .chain(x.iter().scan(0.0, |s, v| {
            *s += v * v;
            Some(*s)
        }))
        .collect();
    let mean = |from: usize, n: usize| (sums[from + n] - sums[from]) / n as f64;
    let (fast, slow, gap) = (ms(2.0), ms(50.0), ms(55.0));
    if x.len() < gap + ms(600.0) {
        return (Vec::new(), Vec::new());
    }
    let last = x.len() - ms(500.0);
    let floor = (0..x.len() - slow)
        .step_by(slow)
        .map(|i| mean(i, slow))
        .fold(0.0f64, f64::max)
        * 1e-4;
    let rise_at =
        |t: usize| 10.0 * ((mean(t, fast) + floor) / (mean(t - gap, slow) + floor)).log10();
    let mut rises: Vec<(f64, usize)> = (gap + ms(100.0)..last)
        .map(|t| (rise_at(t), t))
        .filter(|(rise, _)| *rise >= 6.0)
        .collect();
    rises.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut found: Vec<usize> = Vec::new();
    for (_, t) in rises {
        if found.iter().all(|f| f.abs_diff(t) >= ms(100.0)) {
            found.push(t);
        }
    }
    // Each was found where it stands highest over what went before,
    // which is some milliseconds into it. Its start is the end of the
    // first 2 ms to stand 6 dB over, going back from there unbroken.
    for t in &mut found {
        let mut first = *t;
        while first > gap + 1 && *t - first < ms(20.0) && rise_at(first - 1) >= 6.0 {
            first -= 1;
        }
        *t = first + fast;
    }
    let top = |t: usize| {
        x[t - ms(1.0)..t + ms(10.0)]
            .iter()
            .fold(0.0f64, |m, v| m.max(v.abs()))
    };
    let mut loudest = found.clone();
    loudest.sort_by(|a, b| top(*b).total_cmp(&top(*a)));
    loudest.truncate((found.len() / 4).max(found.len().min(1)));
    (found, loudest)
}
