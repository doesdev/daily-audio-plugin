//! Every number the circuit is made of, in one table, each with where
//! it came from. A number here is a parameter and not a fact until it
//! says `Measured`: when a reading is in, it goes here and nowhere else,
//! and the page's copy (`ui/strip.js`) is held to this by a test.

use kit_dsp::{Arm, Node};

/// Where a value came from, best last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Chosen to behave, with nothing behind it but judgement.
    Guessed,
    /// Worked back from the pitch it has to give.
    Fitted,
    /// The maker's word for the kind of unit.
    Told,
    /// On a drawing of a unit of the same family.
    Drawn,
    /// Read off the part itself.
    Read,
    /// Put on a meter.
    Measured,
}

/// One value: what it is, how much, and where it came from.
#[derive(Debug, Clone, Copy)]
pub struct Value {
    pub what: &'static str,
    pub is: f64,
    pub from: Source,
}

const fn value(what: &'static str, is: f64, from: Source) -> Value {
    Value { what, is, from }
}

use Source::{Drawn, Fitted, Guessed, Read, Told};

// The point the bands meet at.
pub const FED: Value = value("What feeds the point, ohms", 3300.0, Read);
pub const SHUNT: Value = value("From the point to ground, ohms", 620.0, Drawn);
pub const MAKE_UP_IN: Value = value("Into the last amplifier, ohms", 3000.0, Drawn);
pub const MAKE_UP_BACK: Value = value("Round the last amplifier, ohms", 47_000.0, Drawn);
/// How far a band can be turned either way, in dB.
pub const MOST_DB: Value = value("Either way a band turns, dB", 16.0, Told);

// What stands between the two amplifiers besides the bands.
pub const INSERT_OUT: Value = value("Out of the first amplifier, ohms", 47.0, Drawn);
pub const INSERT_LOAD: Value = value("Across the bands' input, ohms", 750.0, Drawn);

/// One coil and the capacitors it is switched between.
pub struct Band {
    pub henries: Value,
    pub farads: [Value; 4],
}

pub const BANDS: [Band; 3] = [
    Band {
        henries: value("The low coil, henries", 2.06, Fitted),
        farads: [
            value("30 Hz, farads", 13.7e-6, Fitted),
            value("60 Hz, farads", 3.3e-6, Read),
            value("120 Hz, farads", 0.854e-6, Fitted),
            value("240 Hz, farads", 0.22e-6, Read),
        ],
    },
    Band {
        henries: value("The middle coil, henries", 0.19, Fitted),
        farads: [
            value("500 Hz, farads", 0.533e-6, Fitted),
            value("800 Hz, farads", 0.208e-6, Fitted),
            value("1.2 kHz, farads", 0.1e-6, Read),
            value("2 kHz, farads", 0.033e-6, Read),
        ],
    },
    Band {
        henries: value("The top coil, henries", 0.0507, Fitted),
        farads: [
            value("3 kHz, farads", 0.056e-6, Read),
            value("5 kHz, farads", 0.02e-6, Read),
            value("7 kHz, farads", 0.01e-6, Read),
            value("10 kHz, farads", 0.0047e-6, Read),
        ],
    },
];

/// What each band's pitches are called.
pub const PITCHES: [[&str; 4]; 3] = [
    ["30 Hz", "60 Hz", "120 Hz", "240 Hz"],
    ["500 Hz", "800 Hz", "1.2 kHz", "2 kHz"],
    ["3 kHz", "5 kHz", "7 kHz", "10 kHz"],
];

// The amplifiers. Both stand on the same supply.
pub const RAIL: Value = value("Where an amplifier stops, volts", RAIL_VOLTS, Guessed);
pub const RAIL_VOLTS: f64 = 13.0;
/// How suddenly it stops: an even power, higher being more sudden. An
/// eighth is found with three square roots.
pub const KNEE: Value = value("How suddenly it stops, a power", 8.0, Guessed);
/// What full scale stands for: +22 dBu, so that 18 dB under it is the
/// +4 dBu a console is lined up at.
pub const FULL_SCALE: Value = value("Full scale, volts", FULL_SCALE_VOLTS, Guessed);
pub const FULL_SCALE_VOLTS: f64 = 13.8;

/// The switch before everything, in dB.
pub const PAD: Value = value("The pad, dB", -20.0, Read);

/// Every value there is.
pub fn sources() -> Vec<(&'static str, Source)> {
    let mut all = vec![
        FED,
        SHUNT,
        MAKE_UP_IN,
        MAKE_UP_BACK,
        MOST_DB,
        INSERT_OUT,
        INSERT_LOAD,
        RAIL,
        KNEE,
        FULL_SCALE,
        PAD,
    ];
    for band in &BANDS {
        all.push(band.henries);
        all.extend(band.farads);
    }
    all.into_iter().map(|v| (v.what, v.from)).collect()
}

/// The point, as the bands find it.
pub const fn node() -> Node {
    Node {
        fed: FED.is,
        loaded: 1.0 / (1.0 / SHUNT.is + 1.0 / MAKE_UP_IN.is),
    }
}

/// Band `n` at its pitch `at`, turned to `gain_db`: how the pot is
/// wired is not known, so what it resists is what the gain asked for
/// takes, and at a gentle setting that is the least sure thing here.
/// None where it is as good as not turned.
pub fn arm(n: usize, at: usize, gain_db: f64) -> Option<Arm> {
    if gain_db.abs() < 0.01 {
        return None;
    }
    let band = BANDS.get(n)?;
    Some(Arm {
        ohms: node().ohms(gain_db)?,
        henries: band.henries.is,
        farads: band.farads.get(at)?.is,
        from: if gain_db > 0.0 { 1.0 } else { 0.0 },
    })
}

/// What is left of the sound between the first amplifier and the bands.
pub fn insert() -> f64 {
    INSERT_LOAD.is / (INSERT_LOAD.is + INSERT_OUT.is)
}

/// From the first amplifier's output to the last one's, with no band
/// turned: about 6 dB up.
pub fn between() -> f64 {
    insert() * node().flat() * MAKE_UP_BACK.is / MAKE_UP_IN.is
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_numbers_are_these() {
        let page = include_str!("../ui/strip.js");
        let from = page.find("export const NODE").unwrap();
        let to = page.find("// The pitches").unwrap();
        let said: Vec<f64> = page[from..to]
            .split(|c: char| !(c.is_ascii_digit() || ".e-".contains(c)))
            .filter_map(|word| word.parse().ok())
            .collect();
        let mut ours = vec![FED.is, SHUNT.is, MAKE_UP_IN.is];
        for band in &BANDS {
            ours.push(band.henries.is);
            ours.extend(band.farads.iter().map(|f| f.is));
        }
        ours.push(MOST_DB.is);
        assert_eq!(said, ours);
    }
}
