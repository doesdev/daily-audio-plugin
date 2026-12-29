//! A change to a sound read in the words its owner used for it
//! (`docs/limiter.md`, "The owner's ear on the seven files").
//!
//! `heard` gives four figures for a whole minute, and on 11 December
//! 2026 the owner ranked nine masters of one minute in words none of
//! the four knew: punchy, softened, pumpy, darker, the sides clearer,
//! and better here than there. So each figure here is one of those
//! words, kept because it puts the files he heard in the order he
//! put them, and the ones that move with time are read section by
//! section as well, since that is how he judged.
//!
//! Nothing here is fitted to a listening test, and each has met one
//! ear on one minute, and then three blind trials of it, where each
//! was right more often than wrong and none often enough to say it was
//! not luck (`docs/limiter.md`, "What the blind trials say of each"). They are for reading beside `heard`, which
//! knows what the sound hides and these do not.
//!
//! It is a tool for tests: it makes room as it goes.

use crate::heard::{lateness, parted};
use kit_dsp::Loudness;

/// The bands the tone and the movement are read in: under 150 Hz,
/// to 500, to 2 kHz, to 6 kHz, and over.
pub const BORDERS: [f32; 4] = [150.0, 500.0, 2000.0, 6000.0];
pub const BANDS: usize = BORDERS.len() + 1;

/// How long a section is, in seconds.
pub const SECTION_S: f32 = 5.0;

/// What a change reads as, in his words.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    /// Louder: integrated loudness after less before, in LU. Two
    /// masters are not compared until this is the same for both.
    pub louder_lu: f64,
    /// Darker, brighter, mids pushed: each band's level after less
    /// before, against the whole, in dB.
    pub tone_db: [f64; BANDS],
    /// Wider, narrower: the side over the middle, after less before.
    pub width_db: f64,
    /// The sides clear: what is new in the side that no fixed filter
    /// accounts for, in dB of the side. Lower is clearer.
    pub side_new_db: f64,
    /// Sparkle: the same over 6 kHz alone.
    pub sparkle_new_db: f64,
    /// Pumpy, muddled, steady: how far each band's gain strays, read
    /// every 5 ms, in dB.
    pub moved_db: [f64; BANDS],
    /// Punchy: of the loudest quarter of the strikes, the middle one.
    /// How much of what a strike holds over 2 kHz in its first 3 ms
    /// is kept, against that band between the strikes, in dB.
    pub edge_db: f64,
    /// And how steep its steepest rise is left, against the whole.
    pub rise_db: f64,
    /// Softened hits: how far the 50 to 150 ms after a strike are
    /// held under the whole, in dB. Under nought is a sag.
    pub sag_db: f64,
    /// The figures that move with time, a section at a time.
    pub sections: Vec<Section>,
}

/// One section of `SECTION_S`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    pub from_s: f32,
    /// How far the gain of 500 Hz to 2 kHz strays, as `moved_db`.
    pub moved_db: f64,
    /// What is new in the side, as `side_new_db`.
    pub side_new_db: f64,
    /// How loud the section was before, against the whole, in dB:
    /// which sections are the hot ones.
    pub level_db: f64,
}

fn db(power: f64) -> f64 {
    10.0 * (power + 1e-30).log10()
}

fn power(x: &[f64]) -> f64 {
    x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64
}

// One second order section, as a low pass or a high pass, by the
// bilinear transform; two with these two sharpnesses are a fourth
// order Butterworth.
const SHARP: [f64; 2] = [0.541_196_1, 1.306_563];

fn pass(x: &[f64], rate: f32, hz: f32, high: bool) -> Vec<f64> {
    SHARP.iter().fold(x.to_vec(), |x, &q| {
        let w = std::f64::consts::TAU * hz as f64 / rate as f64;
        let (alpha, cos) = (w.sin() / (2.0 * q), w.cos());
        let (b0, b1) = match high {
            true => ((1.0 + cos) / 2.0, -(1.0 + cos)),
            false => ((1.0 - cos) / 2.0, 1.0 - cos),
        };
        let (a0, a1, a2) = (1.0 + alpha, -2.0 * cos, 1.0 - alpha);
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        x.iter()
            .map(|&v| {
                let y = (b0 * v + b1 * x1 + b0 * x2 - a1 * y1 - a2 * y2) / a0;
                (x2, x1, y2, y1) = (x1, v, y1, y);
                y
            })
            .collect()
    })
}

// Band `index` of `BANDS`. The same filter goes on the sound before
// and after, so what it does to either is not a difference.
fn band(x: &[f64], rate: f32, index: usize) -> Vec<f64> {
    let over = match index {
        0 => x.to_vec(),
        _ => pass(x, rate, BORDERS[index - 1], true),
    };
    match index < BORDERS.len() {
        true => pass(&over, rate, BORDERS[index], false),
        false => over,
    }
}

// The power of each stretch of `n` samples, end to end.
fn steps(x: &[f64], n: usize) -> Vec<f64> {
    x.chunks_exact(n).map(power).collect()
}

// How far the gain from `before` to `after` strays over stretches of
// 5 ms: the spread of it in dB, over the stretches that are not
// near silence before.
fn moved(before: &[f64], after: &[f64], rate: f32) -> f64 {
    let n = (rate * 0.005) as usize;
    let (b, a) = (steps(before, n), steps(after, n));
    let floor = b.iter().fold(0.0f64, |m, &v| m.max(v)) * 1e-3;
    let gains: Vec<f64> = b
        .iter()
        .zip(&a)
        .filter(|(b, _)| **b > floor)
        .map(|(b, a)| db(*a) - db(*b))
        .collect();
    let mean = gains.iter().sum::<f64>() / gains.len().max(1) as f64;
    (gains.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / gains.len().max(1) as f64).sqrt()
}

// Where the strikes are: where 2 ms of the sound stand 6 dB or more
// over the 50 ms that ended 5 ms before them, 100 ms apart at the
// least, the strongest first. All of them, and the loudest quarter
// of them, by the highest sample in each one's first 10 ms.
fn strikes(x: &[f64], rate: f32) -> (Vec<usize>, Vec<usize>) {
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
    let rise_at = |t: usize| db((mean(t, fast) + floor) / (mean(t - gap, slow) + floor));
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

fn median(mut x: Vec<f64>) -> f64 {
    x.sort_by(f64::total_cmp);
    match x.len() {
        0 => 0.0,
        n if n % 2 == 1 => x[n / 2],
        n => (x[n / 2 - 1] + x[n / 2]) / 2.0,
    }
}

// What is new in `after` that no fixed filter on `before` accounts
// for, as dB of what the filter does account for; and the two parts.
fn new_in(rate: f32, before: &[f64], after: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let narrow = |x: &[f64]| x.iter().map(|&v| v as f32).collect::<Vec<f32>>();
    let (kept, new) = parted(rate, &narrow(before), &narrow(after));
    let wide = |x: Vec<f32>| x.into_iter().map(f64::from).collect::<Vec<f64>>();
    (wide(kept), wide(new))
}

/// What the change from `before` to `after` reads as. Each is left
/// and right, sample by sample; `after` may be late or early by up
/// to a twentieth of a second.
pub fn said(rate: f32, before: &[[f32; 2]], after: &[[f32; 2]]) -> Said {
    let mid = |x: &[[f32; 2]]| {
        x.iter()
            .map(|p| (p[0] + p[1]) as f64 * 0.5)
            .collect::<Vec<f64>>()
    };
    let side = |x: &[[f32; 2]]| {
        x.iter()
            .map(|p| (p[0] - p[1]) as f64 * 0.5)
            .collect::<Vec<f64>>()
    };
    // Lined up by their middles.
    let narrow = |x: &[f64]| x.iter().map(|&v| v as f32).collect::<Vec<f32>>();
    let late = lateness(rate, &narrow(&mid(before)), &narrow(&mid(after)));
    let (before, after) = match late >= 0 {
        true => (before, &after[(late as usize).min(after.len())..]),
        false => (&before[((-late) as usize).min(before.len())..], after),
    };
    let n = before.len().min(after.len());
    let (before, after) = (&before[..n], &after[..n]);
    let (bm, am, bs, as_) = (mid(before), mid(after), side(before), side(after));

    let loud = |x: &[[f32; 2]]| {
        let mut meter = Loudness::new(rate);
        x.iter().for_each(|p| meter.next(p[0], p[1]));
        meter.integrated() as f64
    };
    let whole = db(power(&am)) - db(power(&bm));
    let bands: Vec<(Vec<f64>, Vec<f64>)> = (0..BANDS)
        .map(|i| (band(&bm, rate, i), band(&am, rate, i)))
        .collect();
    // Tone is of all that is there, so of left and right, not of the
    // middle alone: what is only in the sides has a tone too.
    let each = |x: &[[f32; 2]], c: usize| x.iter().map(|p| p[c] as f64).collect::<Vec<f64>>();
    let both = |x: &[[f32; 2]], i: Option<usize>| {
        (0..2)
            .map(|c| match i {
                Some(i) => power(&band(&each(x, c), rate, i)),
                None => power(&each(x, c)),
            })
            .sum::<f64>()
    };
    let all_of = db(both(after, None)) - db(both(before, None));
    let tone_db =
        std::array::from_fn(|i| db(both(after, Some(i))) - db(both(before, Some(i))) - all_of);
    let moved_db = std::array::from_fn(|i| moved(&bands[i].0, &bands[i].1, rate));
    let width_db = (db(power(&as_)) - db(power(&am))) - (db(power(&bs)) - db(power(&bm)));
    let (side_kept, side_new) = new_in(rate, &bs, &as_);
    let side_new_db = db(power(&side_new)) - db(power(&side_kept));
    let top = BORDERS[BORDERS.len() - 1];
    let sparkle_new_db = db(power(&pass(&side_new, rate, top, true)))
        - db(power(&pass(&side_kept, rate, top, true)));

    // At the strikes of the sound before.
    let ms = |t: f32| (rate * t / 1000.0) as usize;
    let (b_top, a_top) = (pass(&bm, rate, 2000.0, true), pass(&am, rate, 2000.0, true));
    let (every, found) = strikes(&bm, rate);
    // What that band was given between the strikes: with the strikes
    // themselves left in, a band that is mostly strikes would be its
    // own yardstick.
    let between = |x: &[f64]| {
        let near = |i: usize| every.iter().any(|&t| i + ms(5.0) >= t && i < t + ms(50.0));
        // Only where strikes were looked for: one at either end,
        // not found, would be counted as what lies between.
        let looked = ms(155.0)..x.len().saturating_sub(ms(500.0));
        let kept: Vec<f64> = looked.filter(|i| !near(*i)).map(|i| x[i]).collect();
        power(&kept)
    };
    let whole_top = db(between(&a_top)) - db(between(&b_top));
    let over = |x: &[f64], t: usize, from: usize, to: usize| db(power(&x[t + from..t + to]));
    // The steepest rise of a 1 ms level across the strike.
    let rise = |x: &[f64], t: usize| {
        let level: Vec<f64> = (t - ms(5.0)..t + ms(7.0))
            .map(|i| power(&x[i..i + ms(1.0)]).sqrt())
            .collect();
        level
            .windows(2)
            .map(|w| w[1] - w[0])
            .fold(1e-12f64, f64::max)
    };
    let edge_db = median(
        found
            .iter()
            .map(|&t| {
                let t = t - ms(1.0);
                over(&a_top, t, 0, ms(4.0)) - over(&b_top, t, 0, ms(4.0)) - whole_top
            })
            .collect(),
    );
    let rise_db = median(
        found
            .iter()
            .map(|&t| 20.0 * (rise(&am, t) / rise(&bm, t)).log10() - whole)
            .collect(),
    );
    let sag_db = median(
        found
            .iter()
            .map(|&t| over(&am, t, ms(50.0), ms(150.0)) - over(&bm, t, ms(50.0), ms(150.0)) - whole)
            .collect(),
    );

    let length = (rate * SECTION_S) as usize;
    let all = db(power(&bm));
    let m = side_kept.len().min(side_new.len());
    let sections = (0..n / length.max(1))
        .map(|k| {
            let (from, to) = (k * length, (k + 1) * length);
            let within = |x: &[f64]| x[from.min(x.len())..to.min(x.len())].to_vec();
            Section {
                from_s: k as f32 * SECTION_S,
                moved_db: moved(&within(&bands[2].0), &within(&bands[2].1), rate),
                side_new_db: db(power(&within(&side_new[..m])))
                    - db(power(&within(&side_kept[..m]))),
                level_db: db(power(&within(&bm))) - all,
            }
        })
        .collect();

    Said {
        louder_lu: loud(after) - loud(before),
        tone_db,
        width_db,
        side_new_db,
        sparkle_new_db,
        moved_db,
        edge_db,
        rise_db,
        sag_db,
        sections,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // A made mix with drums in it: twice a second a low drum with a
    // click on its front, over two held notes in the middle, with a
    // high note and a little hiss in the sides alone.
    fn music(seconds: f32) -> Vec<[f32; 2]> {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 40) as f32 / (1u64 << 23) as f32 - 1.0
        };
        (0..(RATE * seconds) as usize)
            .map(|i| {
                let t = i as f32 / RATE;
                let since = (t + 0.25) % 0.5;
                let turn = |hz: f32, t: f32| (std::f32::consts::TAU * hz * t).sin();
                let drum = 0.5 * turn(70.0, since) * (-since * 14.0).exp()
                    + 0.3 * turn(4000.0, since) * (-since * 600.0).exp();
                let held = 0.12 * turn(220.0, t) + 0.08 * turn(880.0, t);
                let side = 0.03 * turn(7000.0, t) + 0.01 * noise();
                [drum + held + side, drum + held - side]
            })
            .collect()
    }

    // When the strikes of `music` are, in samples.
    fn struck(seconds: f32) -> Vec<usize> {
        (0..(seconds * 2.0) as usize)
            .map(|k| ((k as f32 * 0.5 + 0.25) * RATE) as usize)
            .collect()
    }

    // `x` with a gain that is `gain` from `from_ms` to `to_ms` about
    // each strike at or after `after_s`, and one elsewhere, eased in
    // and out over 1.5 ms outside that so the gain itself makes no
    // click.
    fn at_strikes(
        x: &[[f32; 2]],
        gain: f32,
        from_ms: f32,
        to_ms: f32,
        after_s: f32,
    ) -> Vec<[f32; 2]> {
        let mut out = x.to_vec();
        let ease = 1.5 * RATE / 1000.0;
        for t in struck(x.len() as f32 / RATE) {
            if (t as f32) < after_s * RATE {
                continue;
            }
            let (from, to) = (
                t as f32 + from_ms * RATE / 1000.0,
                t as f32 + to_ms * RATE / 1000.0,
            );
            let (first, last) = (
                (from - ease).max(0.0) as usize,
                ((to + ease) as usize).min(x.len()),
            );
            for (i, p) in out[first..last].iter_mut().enumerate() {
                let at = (first + i) as f32;
                let outside = ((from - at).max(at - to).max(0.0) / ease).min(1.0);
                let depth = 0.5 + 0.5 * (std::f32::consts::PI * outside).cos();
                let g = 1.0 + (gain - 1.0) * depth;
                *p = [p[0] * g, p[1] * g];
            }
        }
        out
    }

    fn near(got: f64, want: f64, within: f64, what: &str) {
        assert!(
            (got - want).abs() <= within,
            "{what}: {got:.2}, not within {within} of {want}"
        );
    }

    #[test]
    fn nothing_changed_reads_as_nothing_in_every_word() {
        let x = music(6.0);
        let got = said(RATE, &x, &x);
        near(got.louder_lu, 0.0, 0.01, "louder");
        got.tone_db.iter().for_each(|&t| near(t, 0.0, 0.01, "tone"));
        got.moved_db
            .iter()
            .for_each(|&m| near(m, 0.0, 0.01, "moved"));
        near(got.width_db, 0.0, 0.01, "width");
        near(got.edge_db, 0.0, 0.01, "edge");
        near(got.rise_db, 0.0, 0.01, "rise");
        near(got.sag_db, 0.0, 0.01, "sag");
        assert!(got.side_new_db < -60.0, "{}", got.side_new_db);
    }

    #[test]
    fn a_gain_and_a_delay_read_as_louder_and_as_nothing_else() {
        let x = music(6.0);
        let mut y: Vec<[f32; 2]> = vec![[0.0; 2]; 100];
        y.extend(x.iter().map(|p| [p[0] * 0.5, p[1] * 0.5]));
        let got = said(RATE, &x, &y);
        near(got.louder_lu, -6.02, 0.05, "louder");
        got.tone_db.iter().for_each(|&t| near(t, 0.0, 0.05, "tone"));
        got.moved_db
            .iter()
            .for_each(|&m| near(m, 0.0, 0.05, "moved"));
        near(got.width_db, 0.0, 0.01, "width");
        near(got.edge_db, 0.0, 0.05, "edge");
        near(got.rise_db, 0.0, 0.05, "rise");
        near(got.sag_db, 0.0, 0.05, "sag");
        assert!(got.side_new_db < -50.0, "{}", got.side_new_db);
    }

    #[test]
    fn the_top_taken_off_reads_as_darker_and_not_as_movement() {
        let x = music(6.0);
        let split = |c: usize| x.iter().map(|p| p[c] as f64).collect::<Vec<f64>>();
        let low = [
            pass(&split(0), RATE, 3000.0, false),
            pass(&split(1), RATE, 3000.0, false),
        ];
        let y: Vec<[f32; 2]> = (0..x.len())
            .map(|i| [low[0][i] as f32, low[1][i] as f32])
            .collect();
        let got = said(RATE, &x, &y);
        assert!(got.tone_db[4] < -20.0, "over 6 kHz: {:.2}", got.tone_db[4]);
        near(got.tone_db[1], 0.2, 0.3, "150 to 500 Hz");
        assert!(got.moved_db[1] < 0.1, "{}", got.moved_db[1]);
    }

    #[test]
    fn a_gain_that_ducks_after_each_strike_reads_as_a_sag_and_as_movement_with_the_edge_kept() {
        let x = music(6.0);
        let y = at_strikes(&x, 0.7, 30.0, 180.0, 0.0);
        let got = said(RATE, &x, &y);
        // 0.7 is 3.1 dB; the whole comes down a little with it.
        assert!((-3.1..-2.0).contains(&got.sag_db), "sag {:.2}", got.sag_db);
        assert!(got.moved_db[2] > 0.5, "moved {:.2}", got.moved_db[2]);
        assert!(got.edge_db > -0.1, "edge {:.2}", got.edge_db);
    }

    #[test]
    fn a_strike_turned_down_for_its_first_milliseconds_loses_its_edge_and_its_rise_and_does_not_sag()
     {
        let x = music(6.0);
        let y = at_strikes(&x, 0.5, -1.0, 8.0, 0.0);
        let got = said(RATE, &x, &y);
        near(got.edge_db, -6.0, 1.0, "edge");
        assert!(got.rise_db < -2.0, "rise {:.2}", got.rise_db);
        near(got.sag_db, 0.0, 0.5, "sag");
    }

    #[test]
    fn sides_turned_down_read_narrower_and_as_clear_and_hiss_put_in_them_reads_as_new() {
        let x = music(6.0);
        let narrowed: Vec<[f32; 2]> = x
            .iter()
            .map(|p| {
                let (m, s) = ((p[0] + p[1]) * 0.5, (p[0] - p[1]) * 0.25);
                [m + s, m - s]
            })
            .collect();
        let got = said(RATE, &x, &narrowed);
        near(got.width_db, -6.02, 0.05, "width");
        assert!(
            got.side_new_db < -40.0,
            "a narrower side read as changed: {:.1}",
            got.side_new_db
        );

        // Hiss a tenth as strong as the side, in the side alone.
        let side_power = power(
            &x.iter()
                .map(|p| (p[0] - p[1]) as f64 * 0.5)
                .collect::<Vec<f64>>(),
        );
        let strength = (side_power * 3.0).sqrt() as f32 * 0.1;
        let mut seed = 0x1234_5678_9abc_def1u64;
        let hissed: Vec<[f32; 2]> = x
            .iter()
            .map(|p| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let h = strength * ((seed >> 40) as f32 / (1u64 << 23) as f32 - 1.0);
                [p[0] + h, p[1] - h]
            })
            .collect();
        let got = said(RATE, &x, &hissed);
        near(got.side_new_db, -20.0, 2.0, "hiss in the side");
        near(got.width_db, 0.04, 0.05, "width with hiss");
    }

    #[test]
    fn what_is_new_in_the_top_of_the_sides_reads_as_sparkle_lost_and_what_is_new_under_it_does_not()
    {
        // Hiss in the side alone, over the top border or under it, as
        // strong either way.
        let x = music(6.0);
        let side = |x: &[[f32; 2]]| {
            let side = x.iter().map(|p| (p[0] - p[1]) as f64 * 0.5);
            side.collect::<Vec<f64>>()
        };
        let of_the_side = power(&side(&x)).sqrt();
        let mut next = crate::signals::noise(3);
        let hiss: Vec<f64> = (0..x.len()).map(|_| next() as f64).collect();
        let hissed = |high: bool| {
            let border = if high { 8000.0 } else { 3000.0 };
            let part = pass(&hiss, RATE, border, high);
            let by = 0.05 * of_the_side / power(&part).sqrt();
            let with = x.iter().zip(&part).map(|(p, h)| {
                let h = (h * by) as f32;
                [p[0] + h, p[1] - h]
            });
            said(RATE, &x, &with.collect::<Vec<_>>())
        };
        let (none, over, under) = (said(RATE, &x, &x), hissed(true), hissed(false));
        near(
            over.side_new_db,
            under.side_new_db,
            1.5,
            "as much new in all",
        );
        assert!(
            over.sparkle_new_db > under.sparkle_new_db + 20.0,
            "over {:.1}, under {:.1}",
            over.sparkle_new_db,
            under.sparkle_new_db
        );
        assert!(none.sparkle_new_db < over.sparkle_new_db - 30.0);
    }

    #[test]
    fn a_change_in_one_section_is_read_in_that_section_and_not_the_other() {
        let x = music(10.0);
        let y = at_strikes(&x, 0.7, 30.0, 180.0, 5.0);
        let got = said(RATE, &x, &y);
        assert_eq!(got.sections.len(), 2);
        assert!(
            got.sections[0].moved_db < 0.05,
            "{}",
            got.sections[0].moved_db
        );
        assert!(
            got.sections[1].moved_db > 0.5,
            "{}",
            got.sections[1].moved_db
        );
        assert_eq!(got.sections[1].from_s, 5.0);
    }

    // Not a test of anything: reads a recording, left and right by
    // turns as f32 at 48 kHz, before and after, and prints every word.
    // `SAID_BEFORE=a.f32 SAID_AFTER=b.f32,c.f32 cargo test --release -p kit-test what_is_said_of_a_recording -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_is_said_of_a_recording() {
        let read = |path: &str| -> Vec<[f32; 2]> {
            let flat: Vec<f32> = std::fs::read(path)
                .unwrap_or_default()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect();
            flat.as_chunks::<2>().0.to_vec()
        };
        let (Ok(before), Ok(after)) = (std::env::var("SAID_BEFORE"), std::env::var("SAID_AFTER"))
        else {
            println!("no recording: set SAID_BEFORE and SAID_AFTER");
            return;
        };
        let before = read(&before);
        let row = |x: &[f64]| {
            x.iter()
                .map(|v| format!("{v:+.2}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        for path in after.split(',') {
            let got = said(RATE, &before, &read(path));
            println!("{path}");
            println!(
                "  louder {:+.2} LU   width {:+.2} dB   side new {:.1} dB   sparkle new {:.1} dB",
                got.louder_lu, got.width_db, got.side_new_db, got.sparkle_new_db
            );
            println!(
                "  tone   {}   (under 150 Hz, to 500, to 2 k, to 6 k, over)",
                row(&got.tone_db)
            );
            println!("  moved  {}", row(&got.moved_db));
            println!(
                "  edge {:+.2} dB   rise {:+.2} dB   sag {:+.2} dB",
                got.edge_db, got.rise_db, got.sag_db
            );
            let hottest = got
                .sections
                .iter()
                .map(|s| s.level_db)
                .fold(f64::MIN, f64::max);
            for s in &got.sections {
                let hot = if s.level_db >= hottest - 0.5 {
                    "  hot"
                } else {
                    ""
                };
                println!(
                    "    from {:>3.0} s: level {:+.1}  moved {:.2}  side new {:.1}{hot}",
                    s.from_s, s.level_db, s.moved_db, s.side_new_db
                );
            }
        }
    }
}
