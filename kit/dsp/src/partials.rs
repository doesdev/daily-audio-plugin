//! The partials of a spectrum: its peaks, where each one's top lies
//! between the bins and how tall it is there, with the skirts a
//! window leaves beside a loud peak taken out.
//!
//! A peak is a bin taller than the one under it and no shorter than
//! the one over it. Its top is found from the parabola through the
//! three bins in dB, as Smith and Serra's PARSHL does (1987), which is
//! about twice as near as the same parabola in plain amplitude. A peak
//! within a few bins of one far louder is that one's window showing,
//! and is left out; it still counts as loud for the peaks beside it,
//! so a skirt cannot hide a partial of its own behind it.
//!
//! Rough Patch reads a chord's roughness by it and Seating Plan tells
//! a chord's notes apart by it.

/// What counts as a partial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartialShape {
    /// Nothing over this is looked for, in Hz.
    pub highest_hz: f64,
    /// A peak this far under the loudest is left out, in amplitude.
    pub floor: f64,
    /// Nothing quieter than this is a partial at all, in amplitude.
    pub silence: f64,
    /// A peak within this many bins of one louder by `sidelobe` or
    /// more, in amplitude, is that one's skirt.
    pub neighbours: f64,
    pub sidelobe: f64,
}

/// Finds the partials among `sizes`, each bin's amplitude, the bins
/// `hz` apart, and puts the loudest, loudest first, in `into` as a
/// pitch in Hz and an amplitude: how many there are. `peaks` is room
/// to work in, as long as half the bins, so nothing is allocated.
pub fn find_partials(
    sizes: &[f64],
    peaks: &mut Vec<(f64, f64)>,
    into: &mut [(f64, f64)],
    hz: f64,
    shape: &PartialShape,
) -> usize {
    peaks.clear();
    if sizes.len() < 4 || into.is_empty() {
        return 0;
    }
    let top = ((shape.highest_hz / hz) as usize).min(sizes.len() - 2);
    let loudest = sizes[1..=top].iter().fold(0.0f64, |m, s| m.max(*s));
    if loudest < shape.silence {
        return 0;
    }
    let floor = (loudest * shape.floor).max(shape.silence);
    for k in 2..top {
        let (l, c, r) = (sizes[k - 1], sizes[k], sizes[k + 1]);
        if c < floor || c <= l || c < r {
            continue;
        }
        // Where the top of the peak lies between the bins, from the
        // parabola through the three in dB, and how tall it is there.
        let (l, c, r) = (l.max(1e-30).ln(), c.ln(), r.max(1e-30).ln());
        let bend = l - 2.0 * c + r;
        let off = match bend < 0.0 {
            true => (0.5 * (l - r) / bend).clamp(-0.5, 0.5),
            false => 0.0,
        };
        let tall = (c - 0.25 * (l - r) * off).exp();
        peaks.push((k as f64 + off, tall));
    }
    // A peak beside a far louder one is the window's skirt of that one.
    // The peaks are in order of pitch, so only those near are looked
    // at; one found to be a skirt is marked by its sign and still
    // counts as loud for those beside it.
    for i in 0..peaks.len() {
        let (bin, tall) = (peaks[i].0, peaks[i].1.abs());
        let near = |&(other, louder): &(f64, f64)| {
            (other - bin).abs() <= shape.neighbours && louder.abs() >= tall * shape.sidelobe
        };
        let before = peaks[..i]
            .iter()
            .rev()
            .take_while(|(other, _)| bin - other <= shape.neighbours)
            .any(near);
        let after = peaks[i + 1..]
            .iter()
            .take_while(|(other, _)| other - bin <= shape.neighbours)
            .any(near);
        if before || after {
            peaks[i].1 = -tall;
        }
    }
    let mut kept = 0;
    for i in 0..peaks.len() {
        if peaks[i].1 > 0.0 {
            peaks[kept] = peaks[i];
            kept += 1;
        }
    }
    peaks.truncate(kept);
    // The loudest, loudest first: only those are put in order.
    let count = peaks.len().min(into.len());
    if peaks.len() > count {
        peaks.select_nth_unstable_by(count, |a, b| b.1.total_cmp(&a.1));
    }
    peaks[..count].sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
    for (to, &(bin, tall)) in into.iter_mut().zip(peaks.iter()) {
        *to = (bin * hz, tall);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Frames;

    const RATE: f64 = 48_000.0;
    const SHAPE: PartialShape = PartialShape {
        highest_hz: 10_000.0,
        floor: 0.001,
        silence: 3e-5,
        neighbours: 6.0,
        sidelobe: 8.0,
    };

    // The amplitudes of one frame of `tones`, as `Frames` hands them
    // over and with the root of a Hann scaled so a tone of one reads
    // one.
    fn sizes_of(tones: &[(f64, f64)]) -> (Vec<f64>, f64) {
        let mut frames = Frames::new(4096);
        let size = frames.size();
        let mut sizes = vec![0.0; size / 2 + 1];
        for n in 0..size * 3 {
            let t = n as f64 / RATE;
            let x: f64 = tones
                .iter()
                .map(|(hz, a)| a * (std::f64::consts::TAU * hz * t).sin())
                .sum();
            frames.next(x as f32, 0.0, |spectra| {
                let (re, im) = spectra.first;
                let scale = std::f64::consts::PI / size as f64;
                for (k, s) in sizes.iter_mut().enumerate() {
                    *s = (re[k] * re[k] + im[k] * im[k]).sqrt() * scale;
                }
            });
        }
        (sizes, RATE / size as f64)
    }

    fn found(tones: &[(f64, f64)], most: usize) -> Vec<(f64, f64)> {
        let (sizes, hz) = sizes_of(tones);
        let mut peaks = Vec::with_capacity(sizes.len());
        let mut into = vec![(0.0, 0.0); most];
        let count = find_partials(&sizes, &mut peaks, &mut into, hz, &SHAPE);
        into.truncate(count);
        into
    }

    #[test]
    fn three_tones_are_found_where_they_are_and_within_a_decibel_and_a_half_of_how_tall() {
        let tones = [(220.0, 0.5), (1234.5, 0.25), (3_300.0, 0.1)];
        let got = found(&tones, 8);

        assert_eq!(got.len(), 3, "found {got:?}");
        for ((hz, a), (want_hz, want_a)) in got.iter().zip(tones.iter()) {
            let bins = (hz - want_hz).abs() / (RATE / 4096.0);
            let db = 20.0 * (a / want_a).log10();
            assert!(bins < 0.1, "{want_hz} Hz found at {hz}");
            assert!(db.abs() < 1.5, "{want_hz} Hz found {db} dB off");
        }
    }

    #[test]
    fn a_loud_tone_is_one_partial_and_not_its_skirts() {
        let got = found(&[(1000.3, 1.0)], 8);

        assert_eq!(got.len(), 1, "found {got:?}");
    }

    #[test]
    fn a_quiet_tone_beside_a_loud_one_is_still_found_past_its_skirt() {
        let got = found(&[(1000.0, 1.0), (1500.0, 0.02)], 8);

        assert_eq!(got.len(), 2, "found {got:?}");
    }

    #[test]
    fn silence_has_no_partials() {
        assert!(found(&[], 8).is_empty());
    }

    #[test]
    fn only_as_many_as_there_is_room_for_and_the_loudest_first() {
        let tones: Vec<(f64, f64)> = (1..=10)
            .map(|k| (200.0 * k as f64, 1.0 / k as f64))
            .collect();
        let got = found(&tones, 4);

        assert_eq!(got.len(), 4);
        for (k, (hz, _)) in got.iter().enumerate() {
            let want = 200.0 * (k + 1) as f64;
            assert!((hz - want).abs() < 2.0, "the {k}th loudest is at {hz}");
        }
    }

    #[test]
    fn nothing_over_the_highest_pitch_is_looked_for() {
        let got = found(&[(500.0, 0.1), (12_000.0, 1.0)], 8);

        assert_eq!(got.len(), 1, "found {got:?}");
        assert!((got[0].0 - 500.0).abs() < 2.0);
    }
}
