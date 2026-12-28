//! The modes found in a sound: `cargo run --example modes -- NAME=FILE@FROM+LONG`,
//! or with nothing, those of the glass made here.
use seed_spike::cast::cast;
use seed_spike::sounds::{RATE, asked, made};

fn main() {
    let named = std::env::args().nth(1).and_then(|a| asked(&a));
    let (name, x) = named.unwrap_or_else(|| made().remove(0));
    let Some(body) = cast(&x, RATE) else {
        return println!("{name}: nothing");
    };
    println!(
        "{name}: root {:.1} Hz, {:.0}% explained",
        body.root_hz,
        100.0 * body.explained
    );
    for m in &body.modes {
        println!(
            "  {:8.1} Hz  {:6.3} of the root  gain {:.3}  rings {:.2} s",
            m.ratio * body.root_hz,
            m.ratio,
            m.gain,
            m.ring * body.ring_s
        );
    }
}
