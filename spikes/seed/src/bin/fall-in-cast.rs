//! Fall In struck as a sound that was brought in, by its own voice as
//! it ships: only what the voice asks of a body is answered otherwise.
//! `fall-in-cast OUT_DIR [NAME=FILE@FROM+LONG ...]`

mod law {
    #[path = "../../../../../plugins/fall-in/src/law.rs"]
    mod shipped;
    pub use shipped::{PARTIALS, harmonic, pull_at, settle_for};
    use std::cell::Cell;

    pub const OURS: usize = 4;
    thread_local! {
        pub static CAST: Cell<[f64; PARTIALS]> = const { Cell::new([1.0; PARTIALS]) };
    }

    pub fn ratios(body: usize) -> [f64; PARTIALS] {
        match body < OURS {
            true => shipped::ratios(body),
            false => CAST.get(),
        }
    }
}
#[allow(dead_code)]
#[path = "../../../../plugins/fall-in/src/voice.rs"]
mod voice;

use law::{CAST, OURS, PARTIALS, harmonic};
use seed_spike::cast::cast;
use seed_spike::heard::{spread, tone};
use seed_spike::sounds::{RATE, asked, made};
use std::path::Path;
use voice::{Shape, Voice};

const LONG: usize = 3 * 48_000;

fn rung(body: usize, pull: f64) -> (Vec<f64>, f64) {
    let s = Shape {
        body,
        pull,
        settle_s: 1.2,
        hold: 0.0,
        bright: 0.6,
        decay_s: 4.0,
        damp: 0.3,
        stray: 0.6,
        release_s: 0.3,
    };
    let mut voice = Voice::new(RATE);
    voice.strike(57, 100, &s);
    let (mut mid, mut side) = (vec![0.0; LONG], vec![0.0; LONG]);
    voice.sound(&s, &mut mid, &mut side);
    (mid, voice.seen(pull).caught)
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = Path::new(args.first().map_or("target/heard", String::as_str)).to_path_buf();
    std::fs::create_dir_all(&out)?;
    let mut sounds = made();
    sounds.extend(args.iter().skip(1).filter_map(|a| asked(a)));
    let write = |name: String, x: &[f64]| {
        let x: Vec<f32> = x.iter().map(|x| (0.35 * x) as f32).collect();
        kit_test::wav::write(&out.join(name), RATE as u32, &[x])
    };
    let shipped: Vec<_> = (0..OURS).map(|b| tone(&rung(b, 0.35).0, RATE)).collect();
    println!(
        "its four bodies: apart {:.1} dB on average, {:.1} at most",
        spread(&shipped).0,
        spread(&shipped).1
    );
    write("4-fall-in-shipped-bar.wav".into(), &rung(0, 0.35).0)?;
    let mut tones = Vec::new();
    for (name, x) in &sounds {
        let Some(body) = cast(x, RATE) else { continue };
        // The loudest of its modes at and over the note, one to each
        // of the voice's overtones, from the lowest up.
        let mut near: Vec<f64> = body
            .modes
            .iter()
            .map(|m| m.ratio)
            .filter(|r| *r > 0.97)
            .collect();
        near.truncate(PARTIALS);
        near.sort_by(f64::total_cmp);
        let found = near.len();
        let far = near.iter().map(|r| (r - harmonic(*r)).abs()).sum::<f64>() / found.max(1) as f64;
        // Over the top of the rate, one is left out by the voice.
        near.resize(PARTIALS, 1e4);
        CAST.set(std::array::from_fn(|k| near[k]));
        let (x, caught) = rung(OURS, 0.35);
        println!(
            "{name:<12} {found:2} overtones, {far:.2} of a note off a harmonic, {:.0}% caught",
            caught * 100.0
        );
        write(format!("4-fall-in-{name}.wav"), &x)?;
        tones.push(tone(&x, RATE));
    }
    println!(
        "bodies of sounds: apart {:.1} dB on average, {:.1} at most",
        spread(&tones).0,
        spread(&tones).1
    );
    Ok(())
}
