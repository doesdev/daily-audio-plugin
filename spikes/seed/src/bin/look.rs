//! What is found in each sound, and what each comes out as.
//! `cargo run --release --bin look -- OUT_DIR [NAME=FILE@FROM+LONG ...]`

use seed_spike::cast::{Body, cast};
use seed_spike::heard::{BANDS, apart, level_db, off_key, peak, spread, tone};
use seed_spike::sounds::{RATE, asked, made};
use seed_spike::tap::{Drips, Note, Seed, Shape, Way};
use std::path::PathBuf;
use std::time::Instant;

// Two bars: a low key, one over it, and one over that.
const PHRASE: &[Note] = &[(0.0, 4.4, 57, 100), (1.2, 3.2, 64, 85), (2.4, 2.0, 72, 95)];
const LONG: f64 = 5.2;

type Tone = [f64; BANDS];

fn mono(x: &[Vec<f32>; 2]) -> Vec<f64> {
    x[0].iter()
        .zip(&x[1])
        .map(|(l, r)| (*l + *r) as f64 * 0.5)
        .collect()
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().map_or("target/heard", String::as_str));
    std::fs::create_dir_all(&out)?;
    let mut sounds = made();
    sounds.extend(args.iter().skip(1).filter_map(|a| asked(a)));
    let write = |name: &str, x: &[Vec<f32>]| {
        kit_test::wav::write(&out.join(format!("{name}.wav")), RATE as u32, x)
    };
    let s = Shape::default();
    let play = |s: &Shape, seed: &Seed| Drips::new(RATE).play(PHRASE, LONG, s, seed);

    println!("FOUND");
    println!("sound      root Hz pitched ring s modes explained  ms to find");
    let mut bodies: Vec<(String, Body)> = Vec::new();
    let casts: Vec<_> = std::thread::scope(|each| {
        let run = |x: &'_ [f64]| {
            let began = Instant::now();
            (cast(x, RATE), began.elapsed().as_secs_f64() * 1e3)
        };
        let all: Vec<_> = sounds
            .iter()
            .map(|(_, x)| each.spawn(move || run(x)))
            .collect();
        all.into_iter().map(|t| t.join().expect("a cast")).collect()
    });
    for ((name, _), (body, took)) in sounds.iter().zip(casts) {
        let Some(body) = body else {
            println!("{name}: nothing in it");
            continue;
        };
        println!(
            "{name:<10} {:7.1} {:>7} {:6.2} {:5} {:8.0}% {took:8.0}",
            body.root_hz,
            body.pitched,
            body.ring_s,
            body.modes.len(),
            body.explained * 100.0
        );
        let loud = 0.5 / peak(&body.sound).max(1e-9);
        let x: Vec<f32> = body.sound.iter().map(|x| (x * loud) as f32).collect();
        write(&format!("0-sound-{name}"), &[x])?;
        bodies.push((name.clone(), body));
    }

    let plain = play(&s, &Seed::plain(RATE));
    write("1-plain", &plain)?;
    let plain_x = mono(&plain);
    let plain_tone = tone(&plain_x, RATE);
    println!(
        "\nplain: {:.1} dB, peak {:.2}",
        level_db(&plain_x),
        peak(&plain_x)
    );

    println!("\nHEARD (the plugin's opening settings, only the sound changed)");
    println!("way    sound      from plain  level     peak   off key (note heard)   nearest sound");
    // Each sound put on the same keys by speed alone, to be told apart
    // from the others at the same pitches.
    let on_keys: Vec<Tone> = bodies
        .iter()
        .map(|(_, b)| {
            tone(
                &mono(&play(&s, &Seed::new(Way::Slice, b.clone(), b, RATE))),
                RATE,
            )
        })
        .collect();
    let mut all: Vec<Tone> = vec![plain_tone];
    for (label, way) in [("cast", Way::Cast), ("slice", Way::Slice)] {
        let (mut tones, mut right) = (Vec::new(), 0);
        for (i, (name, body)) in bodies.iter().enumerate() {
            let seed = Seed::new(way, body.clone(), body, RATE);
            let made = play(&s, &seed);
            write(&format!("2-{label}-{name}"), &made)?;
            let x = mono(&made);
            let t = tone(&x, RATE);
            // On one key, with nothing that bends it.
            let still = Shape {
                rise_st: 0.0,
                give: 0.0,
                ..s
            };
            let one = Drips::new(RATE).play(&[(0.0, 2.0, 64, 100)], 2.0, &still, &seed);
            let (off, share) = off_key(&mono(&one), RATE, 440.0 * 2f64.powf(-5.0 / 12.0));
            let nearest = (0..on_keys.len())
                .min_by(|a, b| apart(&t, &on_keys[*a]).total_cmp(&apart(&t, &on_keys[*b])))
                .unwrap_or(0);
            right += usize::from(nearest == i);
            println!(
                "{label:<6} {name:<10} {:7.1} dB {:+6.1} dB {:6.2}   {:>7} ({:3.0}%)   {}",
                apart(&t, &plain_tone),
                level_db(&x) - level_db(&plain_x),
                peak(&x),
                off.map_or("none".into(), |c| format!("{c:+.0} c")),
                share * 100.0,
                bodies[nearest].0
            );
            tones.push(t);
        }
        let (mean, most) = spread(&tones);
        println!(
            "{label}: apart {mean:.1} dB on average, {most:.1} at most; {right} of {} nearest their own sound\n",
            bodies.len()
        );
        all.extend(tones);
    }

    println!("HOW MANY MODES A BODY NEEDS (dB from all of them)");
    for (name, body) in &bodies {
        let with = |n: usize| {
            let mut fewer = body.clone();
            fewer.modes.truncate(n);
            let seed = Seed::new(Way::Cast, fewer, body, RATE);
            tone(&mono(&play(&s, &seed)), RATE)
        };
        let all = with(usize::MAX);
        let each = [2, 4, 8, 12, 16].map(|n| format!("{n}: {:4.1}", apart(&with(n), &all)));
        println!("{name:<12} {}", each.join("   "));
    }
    println!();
    let dry = Shape { splash: 0.0, ..s };
    let no_splash = tone(&mono(&play(&dry, &Seed::plain(RATE))), RATE);
    println!(
        "plain with no splash: {:.1} dB from plain",
        apart(&no_splash, &plain_tone)
    );
    // One sine struck by each, and then the first body struck by each.
    let rings = [
        ("bubble", Body::plain()),
        (bodies[0].0.as_str(), bodies[0].1.clone()),
    ];
    for (what, body) in rings {
        let mut tones = Vec::new();
        for (name, from) in &bodies {
            let seed = Seed::new(Way::Struck, body.clone(), from, RATE);
            let made = play(&s, &seed);
            write(&format!("3-struck-{what}-by-{name}"), &made)?;
            tones.push(tone(&mono(&made), RATE));
        }
        let from_plain =
            tones.iter().map(|t| apart(t, &no_splash)).sum::<f64>() / tones.len() as f64;
        let (mean, most) = spread(&tones);
        println!(
            "{what} struck by each: apart {mean:.1} dB on average, {most:.1} at most, {from_plain:.1} from plain with no splash"
        );
        all.extend(tones);
    }
    // Any settings and any sound: what a person could reach.
    let mut turn = 5u32;
    let mut any = |from: f64, to: f64| {
        turn ^= turn << 13;
        turn ^= turn >> 17;
        turn ^= turn << 5;
        from + (to - from) * turn as f64 / u32::MAX as f64
    };
    let asked: Vec<(Shape, usize, Way)> = (0..64)
        .map(|i| {
            let s = Shape {
                unrest: any(0.0, 1.0),
                ring_s: 0.005 * 400f64.powf(any(0.0, 1.0)),
                rise_st: any(0.0, 12.0),
                give: any(0.0, 200.0),
                splash: any(0.0, 1.0),
                ..Shape::default()
            };
            (
                s,
                i % bodies.len(),
                [Way::Cast, Way::Slice, Way::Struck][i % 3],
            )
        })
        .collect();
    let reached: Vec<Tone> = std::thread::scope(|each| {
        let (bodies, play) = (&bodies, &play);
        let runs: Vec<_> = asked
            .chunks(8)
            .map(|some| {
                each.spawn(move || {
                    let one = |(s, i, way): &(Shape, usize, Way)| {
                        let body = &bodies[*i].1;
                        tone(
                            &mono(&play(s, &Seed::new(*way, body.clone(), body, RATE))),
                            RATE,
                        )
                    };
                    some.iter().map(one).collect::<Vec<_>>()
                })
            })
            .collect();
        runs.into_iter()
            .flat_map(|r| r.join().expect("a run"))
            .collect()
    });
    println!(
        "64 settings at random, each with a sound: apart {:.1} dB on average, {:.1} at most",
        spread(&reached).0,
        spread(&reached).1
    );
    println!(
        "everything: apart {:.1} dB on average, {:.1} at most",
        spread(&all).0,
        spread(&all).1
    );
    Ok(())
}
