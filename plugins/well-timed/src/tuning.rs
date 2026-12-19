//! Where two notes meet, and how fast they beat there.
//!
//! Two notes of a chord share an overtone, or nearly: the third of the
//! lower lies beside the second of a fifth above it. Nearly is what is
//! heard as beating, as many swells a second as the two are hertz
//! apart. This moves the upper note by a few cents, so that the swells
//! come a whole number of times in a whole note of the song.

/// The most overtones a note has, the note itself among them.
pub const PARTIALS: usize = 32;
/// The most swells in a whole note that are asked for.
pub const MOST: f64 = 32.0;
/// What "Nearest" picks from: note values, plain and triplet.
const VALUES: [f64; 10] = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0];

/// The whole numbers each interval of the scale stands nearest, the
/// upper note's first. The page has the same list (`ui/meeting.js`).
const RATIOS: [(u32, u32); 12] = [
    (1, 1),
    (16, 15),
    (9, 8),
    (6, 5),
    (5, 4),
    (4, 3),
    (7, 5),
    (3, 2),
    (8, 5),
    (5, 3),
    (9, 5),
    (15, 8),
];

/// Which overtone of the lower note lies beside which of the upper,
/// `semis` semitones above it, counted with the note itself as 1.
/// None where they would meet above every overtone a note has.
pub fn meeting(semis: i32) -> Option<(usize, usize)> {
    if semis <= 0 {
        return None;
    }
    let (over, under) = RATIOS[(semis % 12) as usize];
    let (mut low, mut high) = (over as usize, under as usize);
    for _ in 0..semis / 12 {
        match high % 2 {
            0 => high /= 2,
            _ => low *= 2,
        }
    }
    (low <= PARTIALS).then_some((low, high))
}

pub fn hz_of(key: u8) -> f64 {
    440.0 * 2f64.powf((key as f64 - 69.0) / 12.0)
}

pub fn cents(hz: f64, from: f64) -> f64 {
    1200.0 * (hz / from).log2()
}

/// The next slower count that still comes out whole.
fn slower(count: f64) -> Option<f64> {
    let half = count / 2.0;
    (half >= 1.0 && half.fract() == 0.0).then_some(half)
}

/// How many swells in a whole note, over nought where the upper note
/// is sharp of the pure interval. `low` is the lower note as it
/// sounds, `tempered` the upper as it is played, `whole_hz` how many
/// whole notes go by in a second. `asked` is the count wanted, None
/// for the note value nearest what the interval does by itself; one
/// that would move the note by more than `reach` cents is halved until
/// it does not.
pub fn count(
    low: f64,
    tempered: f64,
    (p, q): (usize, usize),
    whole_hz: f64,
    asked: Option<f64>,
    reach: f64,
) -> f64 {
    let off = |count: f64| {
        let hz = tuned(low, (p, q), count, whole_hz);
        match hz > 0.0 {
            true => cents(hz, tempered).abs(),
            false => f64::MAX,
        }
    };
    let side = |count: f64| match off(count) <= off(-count) {
        true => count,
        false => -count,
    };
    match asked {
        Some(asked) => {
            let mut next = Some(asked);
            while let Some(count) = next {
                let count = side(count);
                if off(count) <= reach {
                    return count;
                }
                next = slower(count.abs());
            }
        }
        None => {
            let near = VALUES
                .iter()
                .map(|v| side(*v))
                .min_by(|a, b| off(*a).total_cmp(&off(*b)));
            if let Some(near) = near.filter(|n| off(*n) <= reach) {
                return near;
            }
        }
    }
    // Nothing asked for is near enough: the whole number of swells
    // nearest what it does by itself, and one rather than none.
    let itself = (q as f64 * tempered - p as f64 * low) / whole_hz;
    match itself.round() {
        0.0 => 1f64.copysign(itself),
        whole => whole,
    }
}

/// Where the upper note is, beating `count` times in a whole note.
pub fn tuned(low: f64, (p, q): (usize, usize), count: f64, whole_hz: f64) -> f64 {
    (p as f64 * low + count * whole_hz) / q as f64
}

/// The same for a key's second string, always above the first.
pub fn twin_count(hz: f64, whole_hz: f64, asked: f64, reach: f64) -> f64 {
    let mut at = asked;
    while cents(hz + at * whole_hz, hz) > reach {
        match slower(at) {
            Some(next) => at = next,
            None => return 1.0,
        }
    }
    at
}
