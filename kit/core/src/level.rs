//! Loudness, as gain, as decibels and as the fraction a meter shows.

/// The quietest a meter shows; anything under reads as silent.
pub const FLOOR_DB: f32 = -60.0;

/// The most a level is told as: 60 dB over full scale, past which there
/// is nothing more to know. Full scale is 1.
pub const MOST_TOLD: f64 = 2.0;

pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

pub fn gain_to_db(gain: f32) -> f32 {
    20.0 * gain.max(1e-9).log10()
}

/// A linear peak as a meter's fraction: 0 at the floor, 1 at full scale,
/// and as far over 1 as the peak is over full scale, so a meter can say
/// by how much it clipped. The page draws it full from 1 up.
pub fn to_fraction(peak: f32) -> f64 {
    (((gain_to_db(peak) - FLOOR_DB) / -FLOOR_DB) as f64).clamp(0.0, MOST_TOLD)
}

/// The decibels a meter's fraction stands for.
pub fn fraction_to_db(fraction: f64) -> f32 {
    FLOOR_DB + fraction.clamp(0.0, MOST_TOLD) as f32 * -FLOOR_DB
}

/// The number an editor shows for a meter's fraction, in dB: whole up to
/// full scale, and over it how far over, to a tenth. Allocates: not for
/// the audio thread.
pub fn says(fraction: f64) -> String {
    let db = fraction_to_db(fraction);
    match db >= 0.05 {
        true => format!("+{db:.1}"),
        // Nought added, so what rounds to nought has no sign.
        false => format!("{:.0}", db.round() + 0.0),
    }
}

/// Whether a sample is over full scale, where a level meter's fraction
/// is over 1 and its lamp comes on: the one thing the kit calls a clip.
/// One at full scale to the bit has lost nothing: it is what a ceiling
/// at 0 dB holds to.
pub fn clips(sample: f32) -> bool {
    sample.abs() > 1.0
}

/// The loudest sample of a block.
pub fn peak(block: &[f32]) -> f32 {
    block.iter().fold(0.0, |m, s| m.max(s.abs()))
}

/// A reading as the share of its span it is, for a meter that is not a
/// level: loudness, a range, a true peak over full scale. Nothing at
/// all is nought.
pub fn told(reading: f32, (from, to): (f32, f32)) -> f64 {
    match reading.is_finite() {
        true => ((reading - from) / (to - from)).clamp(0.0, 1.0) as f64,
        false => 0.0,
    }
}

/// A share back as its reading, or none for nothing at all.
pub fn read(share: f64, (from, to): (f32, f32)) -> Option<f32> {
    (share > 0.0).then_some(from + share as f32 * (to - from))
}

/// The span a true peak is told across, in dB.
pub const PEAK_SPAN: (f32, f32) = (-60.0, 6.0);

/// How far a band's lean is told either way, in dB
/// (`kit_dsp::BandRide::lean`): the meter's fraction is
/// `(lean + LEAN_DB) / (2 * LEAN_DB)`, which is how `kit/ui/limit.js`
/// reads it.
pub const LEAN_DB: f32 = 12.0;

/// A lean in dB as its meter tells it.
pub fn lean_told(db: f32) -> f64 {
    (((db + LEAN_DB) / (2.0 * LEAN_DB)).clamp(0.0, 1.0)) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_and_decibels_round_trip() {
        for db in [-60.0, -18.0, -6.0, 0.0, 6.0] {
            let back = gain_to_db(db_to_gain(db));
            assert!((back - db).abs() < 1e-4, "{db}: {back}");
        }
    }

    #[test]
    fn a_meter_runs_from_the_floor_to_full_scale_and_past_it() {
        let cases = [
            (0.0, 0.0),
            (1.0, 1.0),
            (db_to_gain(6.0), 1.1),
            (0.001, 0.0),
            // As far past as it is told, whatever comes.
            (db_to_gain(90.0), MOST_TOLD),
            (f32::INFINITY, MOST_TOLD),
        ];

        for (peak, want) in cases {
            assert!((to_fraction(peak) - want).abs() < 1e-6, "{peak}");
        }
        assert!((to_fraction(db_to_gain(-30.0)) - 0.5).abs() < 1e-4);
        assert!((fraction_to_db(0.5) - -30.0).abs() < 1e-4);
        assert!((fraction_to_db(to_fraction(db_to_gain(3.2))) - 3.2).abs() < 1e-4);
    }

    #[test]
    fn a_sample_clips_where_its_meter_is_over_full() {
        let under = db_to_gain(-0.01);
        for (sample, clip) in [(0.5, false), (under, false), (1.0, false), (-1.2, true)] {
            assert_eq!(clips(sample), clip, "{sample}");
            assert_eq!(to_fraction(sample.abs()) > 1.0, clip, "{sample}");
        }
        assert!(!clips(f32::NAN));
    }

    #[test]
    fn a_level_over_full_scale_says_how_far_over_it_is() {
        let cases = [
            (-30.0, "-30"),
            (0.0, "0"),
            // Nearer to it than half a dB is at it, with no sign.
            (-0.3, "0"),
            // Too little over to be a tenth of anything.
            (0.04, "0"),
            (0.1, "+0.1"),
            (3.2, "+3.2"),
            (12.0, "+12.0"),
        ];

        for (db, want) in cases {
            assert_eq!(says(to_fraction(db_to_gain(db))), want, "{db} dB");
        }
    }

    #[test]
    fn a_reading_is_told_as_a_share_of_its_span_and_read_back() {
        for (reading, share) in [(-60.0, 0.0), (6.0, 1.0), (-27.0, 0.5), (40.0, 1.0)] {
            assert_eq!(told(reading, PEAK_SPAN), share);
        }
        assert_eq!(told(f32::NEG_INFINITY, PEAK_SPAN), 0.0);
        assert_eq!(read(0.0, PEAK_SPAN), None);
        assert_eq!(read(0.5, PEAK_SPAN), Some(-27.0));
    }

    #[test]
    fn a_lean_of_nothing_is_told_as_the_middle() {
        for (db, share) in [(0.0, 0.5), (-12.0, 0.0), (6.0, 0.75), (30.0, 1.0)] {
            assert_eq!(lean_told(db), share);
        }
    }
}
