//! What the drops cost at their worst: sixteen keys held, a drop each
//! 32nd at 180 beats a minute, ringing for two seconds, so that all 64
//! are ringing at once. The plugin's budget is a tenth of a core.

use drip_feed::{DripFeed, RATE as DROPS, RING};
use seed_spike::cast::{Body, MODES, Mode};
use seed_spike::sounds::RATE;
use seed_spike::stock::played;
use seed_spike::tap::{Drips, Note, Seed, Shape, Way};
use std::time::Instant;

const LONG: f64 = 4.0;

fn main() {
    let notes: Vec<Note> = (0..16).map(|k| (0.0, LONG, 45 + 2 * k, 100)).collect();
    let share = |f: &mut dyn FnMut()| {
        let least = (0..5)
            .map(|_| {
                let began = Instant::now();
                f();
                began.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min);
        100.0 * least / LONG
    };
    let set = [(DROPS, 5.0), (RING, 2000.0)];
    let was = share(&mut || {
        std::hint::black_box(played::<DripFeed>(&set, &notes, LONG));
    });
    println!("the plugin as it ships: {was:.1}% of a core");
    let s = Shape {
        beat_s: 60.0 / 180.0 / 8.0,
        ring_s: 2.0,
        ..Shape::default()
    };
    let sound: Vec<f64> = (0..48_000).map(|i| (i as f64 * 0.05).sin()).collect();
    for n in [1, 4, 8, 12, 16, MODES] {
        let modes = (0..n)
            .map(|k| Mode {
                ratio: 1.0 + 0.37 * k as f64,
                gain: 0.3,
                ring: 1.0,
            })
            .collect();
        let body = Body {
            modes,
            sound: sound.clone(),
            ..Body::plain()
        };
        let cost = |way: Way| {
            let seed = Seed::new(way, body.clone(), &body, RATE);
            share(&mut || {
                std::hint::black_box(Drips::new(RATE).play(&notes, LONG, &s, &seed));
            })
        };
        let slice = if n == 1 {
            format!(", a slice {:.1}%", cost(Way::Slice))
        } else {
            String::new()
        };
        println!(
            "{n:2} modes: struck once {:.1}%, struck by a slice {:.1}%{slice}",
            cost(Way::Cast),
            cost(Way::Struck)
        );
    }
}
