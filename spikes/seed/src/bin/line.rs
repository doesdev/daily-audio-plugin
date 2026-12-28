//! How far apart the instruments we have are, as they open, from what
//! each `line-NAME` says: a measure to hold the rest against.

use seed_spike::heard::{BANDS, apart, spread};

fn main() {
    let said = std::io::read_to_string(std::io::stdin()).expect("what each says");
    let all: Vec<(&str, [f64; BANDS])> = said
        .lines()
        .filter_map(|l| {
            let mut words = l.split(' ');
            let name = words.next()?;
            let tone: Vec<f64> = words.filter_map(|w| w.parse().ok()).collect();
            Some((name, tone.try_into().ok()?))
        })
        .collect();
    let tones: Vec<_> = all.iter().map(|a| a.1).collect();
    let (mean, most) = spread(&tones);
    println!(
        "{} instruments as they open: apart {mean:.1} dB on average, {most:.1} at most",
        all.len()
    );
    if let Some(drip) = all.iter().find(|a| a.0 == "drip-feed") {
        for (name, tone) in &all {
            println!("  drip-feed to {name:<12} {:.1}", apart(tone, &drip.1));
        }
    }
}
