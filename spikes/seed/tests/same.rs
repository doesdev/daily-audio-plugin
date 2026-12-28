//! What must hold for any of this to be worth adding to an instrument
//! people already have.

use drip_feed::{DripFeed, RISE, SPLASH};
use seed_spike::cast::{Body, cast};
use seed_spike::heard::level_db;
use seed_spike::sounds::{RATE, made};
use seed_spike::stock::played;
use seed_spike::tap::{Drips, Note, Seed, Shape, Way};

const KEYS: &[Note] = &[(0.0, 2.5, 57, 100), (0.5, 2.0, 69, 90)];

fn wide(x: &[f32]) -> Vec<f64> {
    x.iter().map(|x| *x as f64).collect()
}

#[test]
fn with_no_sound_brought_in_it_is_the_drip_feed_it_was() {
    let s = Shape {
        rise_st: 0.0,
        splash: 0.0,
        ..Shape::default()
    };
    let was = played::<DripFeed>(&[(RISE, 0.0), (SPLASH, 0.0)], KEYS, 3.0);
    let is = Drips::new(RATE).play(KEYS, 3.0, &s, &Seed::plain(RATE));
    let left: Vec<f64> = was[0]
        .iter()
        .zip(&is[0])
        .map(|(a, b)| (a - b) as f64)
        .collect();
    let under = level_db(&left) - level_db(&wide(&was[0]));
    assert!(under < -80.0, "{under} dB under");
}

#[test]
fn a_sound_changes_what_a_drop_is_and_never_when_it_falls() {
    let s = Shape::default();
    let fell = |seed: &Seed| {
        let mut drips = Drips::new(RATE);
        drips.play(KEYS, 3.0, &s, seed);
        drips.falls
    };
    let plain = fell(&Seed::plain(RATE));
    assert!(plain.len() > 12, "{}", plain.len());
    for (name, x) in made() {
        let body = cast(&x, RATE).expect("a body");
        for way in [Way::Cast, Way::Slice, Way::Struck] {
            let seed = Seed::new(way, body.clone(), &body, RATE);
            assert_eq!(fell(&seed), plain, "{name} {way:?}");
        }
    }
}

#[test]
fn a_struck_body_plays_the_key_it_is_asked_for() {
    let s = Shape {
        rise_st: 0.0,
        give: 0.0,
        ..Shape::default()
    };
    let x: Vec<f64> = made().remove(0).1;
    let body: Body = cast(&x, RATE).expect("a glass");
    let seed = Seed::new(Way::Cast, body.clone(), &body, RATE);
    for key in [57u8, 64, 69, 76] {
        let hz = 440.0 * 2f64.powf((key as f64 - 69.0) / 12.0);
        let out = Drips::new(RATE).play(&[(0.0, 2.0, key, 100)], 2.0, &s, &seed);
        // How much of it there is at a pitch. A pitch follower is no
        // judge of a glass, whose overtones are no harmonics of it.
        let x = wide(&out[0]);
        let at = |hz: f64| {
            let sum = x.iter().enumerate().fold((0.0, 0.0), |a, (i, x)| {
                let (s, c) = (std::f64::consts::TAU * hz * i as f64 / RATE).sin_cos();
                (a.0 + x * c, a.1 + x * s)
            });
            sum.0.hypot(sum.1)
        };
        let off = (-60..=60)
            .max_by(|a, b| {
                let hz = |c: i32| hz * 2f64.powf(c as f64 / 1200.0);
                at(hz(*a)).total_cmp(&at(hz(*b)))
            })
            .unwrap_or(99);
        assert!(off.abs() <= 8, "{key}: {off} cents");
    }
}
