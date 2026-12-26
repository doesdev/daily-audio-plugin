//! Loudness, as gain, as decibels and as the fraction a meter shows.

/// The quietest a meter shows; anything under reads as silent.
pub const FLOOR_DB: f32 = -60.0;

pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

pub fn gain_to_db(gain: f32) -> f32 {
    20.0 * gain.max(1e-9).log10()
}

/// A linear peak as a meter's fraction: 0 at the floor, 1 at full scale.
pub fn to_fraction(peak: f32) -> f64 {
    ((gain_to_db(peak) - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0) as f64
}

/// The decibels a meter's fraction stands for.
pub fn fraction_to_db(fraction: f64) -> f32 {
    FLOOR_DB + fraction.clamp(0.0, 1.0) as f32 * -FLOOR_DB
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
    fn a_meter_runs_from_the_floor_to_full_scale() {
        let cases = [(0.0, 0.0), (1.0, 1.0), (2.0, 1.0), (0.001, 0.0)];

        for (peak, want) in cases {
            assert!((to_fraction(peak) - want).abs() < 1e-6, "{peak}");
        }
        assert!((to_fraction(db_to_gain(-30.0)) - 0.5).abs() < 1e-4);
        assert!((fraction_to_db(0.5) - -30.0).abs() < 1e-4);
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
