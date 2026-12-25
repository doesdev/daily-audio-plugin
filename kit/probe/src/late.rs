//! How late one sound is behind another, to a part of a frame.

use kit_dsp::Fft;

/// How late what came out is behind what went in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Late {
    /// In frames: less than nought where what "came out" is ahead.
    pub frames: f64,
    /// From 0 to 1: how much of the one is the other, that much later.
    pub sure: f64,
    /// Whether it comes out upside down.
    pub upside_down: bool,
}

/// Finds it, up to `most` frames either way, from as much of the two as
/// is given. `None` where one of them is silent.
///
/// Each pitch is first brought most of the way to one loudness, so a
/// bass that is most of the sound does not blur the answer over half of
/// its long wave.
pub fn find_late(before: &[f32], after: &[f32], most: usize) -> Option<Late> {
    let long = before.len().min(after.len());
    if long < 64 {
        return None;
    }
    let size = (long + most + 1).next_power_of_two().max(256);
    let fft = Fft::new(size);
    let of = |sound: &[f32]| {
        let mut re = vec![0.0; size];
        let mut im = vec![0.0; size];
        re.iter_mut()
            .zip(&sound[..long])
            .for_each(|(to, x)| *to = *x as f64);
        fft.run(&mut re, &mut im, false);
        (re, im)
    };
    let (ar, ai) = of(before);
    let (br, bi) = of(after);
    let power = |re: &[f64], im: &[f64]| -> f64 {
        re.iter().zip(im).map(|(r, i)| r * r + i * i).sum::<f64>() / size as f64
    };
    if power(&ar, &ai) < 1e-9 || power(&br, &bi) < 1e-9 {
        return None;
    }
    let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
    let mut whole = 0.0;
    for k in 0..size {
        // After against before: turned by as much as it is late.
        let (x, y) = (br[k] * ar[k] + bi[k] * ai[k], bi[k] * ar[k] - br[k] * ai[k]);
        let much = (x * x + y * y).sqrt();
        let weight = much.powf(-0.7);
        if weight.is_finite() {
            (re[k], im[k]) = (x * weight, y * weight);
            whole += much * weight;
        }
    }
    fft.run(&mut re, &mut im, true);
    let at = |lag: isize| re[lag.rem_euclid(size as isize) as usize];
    let most = most as isize;
    let best = (-most..=most).max_by(|a, b| at(*a).abs().total_cmp(&at(*b).abs()))?;
    let peak = at(best);
    // Between the frames either side, where the top of the hump is.
    let side = |by: isize| at(best + by) * peak.signum();
    let bend = side(-1) - 2.0 * peak.abs() + side(1);
    let part = match bend < 0.0 {
        true => 0.5 * (side(-1) - side(1)) / bend,
        false => 0.0,
    };
    Some(Late {
        frames: best as f64 + part.clamp(-0.5, 0.5),
        sure: (peak.abs() / whole.max(1e-30)).min(1.0),
        upside_down: peak < 0.0,
    })
}

/// Where in `within` the whole of `sound` lies, and how nearly what is
/// there is that sound, from 0 to 1: for one that was played and then
/// recorded with nothing done to it but its loudness.
pub fn find_whole(sound: &[f32], within: &[f32]) -> Option<(usize, f64)> {
    let places = within.len().checked_sub(sound.len())? + 1;
    let own: f64 = sound.iter().map(|x| (*x as f64).powi(2)).sum();
    if own <= 0.0 {
        return None;
    }
    let size = (within.len() + 1).next_power_of_two();
    let fft = Fft::new(size);
    // Both through one transform, as the two parts of a complex sound.
    let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
    re.iter_mut()
        .zip(within)
        .for_each(|(to, x)| *to = *x as f64);
    im.iter_mut().zip(sound).for_each(|(to, x)| *to = *x as f64);
    fft.run(&mut re, &mut im, false);
    let (mut cr, mut ci) = (vec![0.0; size], vec![0.0; size]);
    for k in 0..size {
        let m = (size - k) % size;
        let (wr, wi) = ((re[k] + re[m]) * 0.5, (im[k] - im[m]) * 0.5);
        let (sr, si) = ((im[k] + im[m]) * 0.5, (re[m] - re[k]) * 0.5);
        cr[k] = wr * sr + wi * si;
        ci[k] = wi * sr - wr * si;
    }
    fft.run(&mut cr, &mut ci, true);
    let mut there: f64 = within[..sound.len()]
        .iter()
        .map(|x| (*x as f64).powi(2))
        .sum();
    let mut best = (0, 0.0f64);
    for at in 0..places {
        let alike = cr[at] / size as f64 / (own * there.max(own * 1e-9)).sqrt();
        if alike > best.1 {
            best = (at, alike);
        }
        if let Some(next) = within.get(at + sound.len()) {
            there += (*next as f64).powi(2) - (within[at] as f64).powi(2);
        }
    }
    Some((best.0, best.1.min(1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made;

    const N: usize = 32_768;

    // Something like music: a loud low note, and quiet noise over it.
    fn sound() -> Vec<f32> {
        let mut noise = made::noise(5);
        (0..N)
            .map(|i| {
                let low = (i as f64 * 55.0 * std::f64::consts::TAU / 48_000.0).sin();
                (low * 0.5 + noise() * 0.02) as f32
            })
            .collect()
    }

    #[test]
    fn a_sound_held_back_is_found_to_be_as_late_as_it_was_held() {
        for by in [0usize, 1, 17, 480, 8191] {
            for sign in [1.0, -1.0] {
                let before = sound();
                let mut held = made::late(by);
                let after: Vec<f32> = before
                    .iter()
                    .map(|x| (held(*x as f64) * sign * 0.3) as f32)
                    .collect();
                let late = find_late(&before, &after, 16_384).expect("there is sound");
                assert!((late.frames - by as f64).abs() < 0.05, "{by}: {late:?}");
                assert_eq!(late.upside_down, sign < 0.0);
                assert!(late.sure > 0.6, "{late:?}");
                // And ahead, the other way about.
                let ahead = find_late(&after, &before, 16_384).unwrap();
                assert!((ahead.frames + by as f64).abs() < 0.05, "{by}: {ahead:?}");
            }
        }
    }

    #[test]
    fn a_filter_and_a_bend_do_not_hide_how_late_it_is() {
        let before = sound();
        let (mut held, mut dark) = (made::late(300), made::lowpass(6000.0, 48_000.0));
        let after: Vec<f32> = before
            .iter()
            .map(|x| (dark(held(*x as f64)) * 3.0).tanh() as f32)
            .collect();
        let late = find_late(&before, &after, 16_384).unwrap();
        assert!((late.frames - 300.0).abs() < 3.0, "{late:?}");
    }

    #[test]
    fn two_sounds_with_nothing_in_common_are_not_sure_of_anything() {
        let (mut a, mut b) = (made::noise(3), made::noise(977));
        let one: Vec<f32> = (0..N).map(|_| a() as f32 * 0.1).collect();
        let other: Vec<f32> = (0..N).map(|_| b() as f32 * 0.1).collect();
        let late = find_late(&one, &other, 16_384).unwrap();
        assert!(late.sure < 0.1, "{late:?}");
        assert_eq!(find_late(&one, &vec![0.0; N], 100), None);
    }

    #[test]
    fn a_sound_is_found_where_it_was_played_with_louder_all_round_it() {
        let mut next = made::noise(5);
        let sound: Vec<f32> = (0..6000)
            .map(|i| (i as f32 * 0.13).sin() * (i as f32 / 9000.0) * 0.1)
            .collect();
        let mut within: Vec<f32> = (0..10_000).map(|_| next() as f32).collect();
        for (to, x) in within[2345..].iter_mut().zip(&sound) {
            *to = x * 0.5;
        }
        let (at, alike) = find_whole(&sound, &within).expect("it is there");
        assert_eq!(at, 2345);
        assert!(alike > 0.999, "{alike}");
        within[2345..8345]
            .iter_mut()
            .for_each(|x| *x = next() as f32);
        assert!(
            find_whole(&sound, &within).unwrap().1 < 0.2,
            "it is not there"
        );
        assert_eq!(find_whole(&within, &sound), None, "it cannot be there");
    }
}
