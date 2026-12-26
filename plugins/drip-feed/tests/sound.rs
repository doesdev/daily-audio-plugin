//! What Drip Feed itself promises: written before the code that keeps
//! each promise.

use drip_feed::faucet::{TABLE, flow, intervals};
use drip_feed::{
    APART, DripFeed, EIGHTH, GIVE, QUARTER, RATE, RING, RISE, SPLASH, SWELL, TOUCH, UNREST, WIDTH,
};
use kit::{Event, Param, Plugin, Runner, Transport};

const HZ: f32 = 48_000.0;
const BLOCK: usize = 256;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;
// A4.
const KEY: u8 = 69;
const KEY_HZ: f64 = 440.0;

struct Played {
    left: Vec<f32>,
    right: Vec<f32>,
    meters: Vec<f64>,
}

// Short clean drops, so that each can be told from the next.
fn set(more: &[(usize, f64)]) -> Runner<DripFeed> {
    let mut runner = Runner::<DripFeed>::new(HZ, BLOCK);
    let plain = [
        (RING, 30.0),
        (RISE, 0.0),
        (SPLASH, 0.0),
        (GIVE, 0.0),
        (TOUCH, 0.0),
    ];
    for &(index, value) in plain.iter().chain(more) {
        let p: &Param = &DripFeed::PARAMS[index];
        runner.params[index] = p.normalized(value);
    }
    runner
}

fn at_tempo(bpm: f64) -> Transport {
    Transport {
        tempo: Some(bpm),
        ..Transport::default()
    }
}

fn play(runner: &mut Runner<DripFeed>, notes: &[(f32, [u8; 3])], seconds: f32, bpm: f64) -> Played {
    let frames = (seconds * HZ) as usize;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for &(at, data) in notes {
            let offset = (at * HZ) as usize;
            if (start..start + n).contains(&offset) {
                runner.push(Event {
                    offset: (offset - start) as u32,
                    data,
                });
            }
        }
        let mut made = [vec![0.0; n], vec![0.0; n]];
        runner.run(
            n,
            at_tempo(bpm),
            |_, _, into| into.fill(0.0),
            |ch, at, from| made[ch][at..at + from.len()].copy_from_slice(from),
            |_| {},
        );
        left.extend_from_slice(&made[0]);
        right.extend_from_slice(&made[1]);
        start += n;
    }
    Played {
        left,
        right,
        meters: runner.meters().to_vec(),
    }
}

fn held(key: u8) -> Vec<(f32, [u8; 3])> {
    vec![(0.0, [ON, key, 100])]
}

fn mono(p: &Played) -> Vec<f64> {
    p.left
        .iter()
        .zip(&p.right)
        .map(|(l, r)| 0.5 * (*l as f64 + *r as f64))
        .collect()
}

// Where each drop starts, in seconds: the sound rising out of a quiet
// that has lasted a few milliseconds.
fn onsets(x: &[f64]) -> Vec<f64> {
    let top = x.iter().fold(0.0f64, |a, s| a.max(s.abs()));
    if top == 0.0 {
        return Vec::new();
    }
    let (mut quiet, mut out) = (usize::MAX / 2, Vec::new());
    let hush = (0.004 * HZ as f64) as usize;
    for (i, s) in x.iter().enumerate() {
        if s.abs() > 0.05 * top {
            if quiet >= hush {
                out.push(i as f64 / HZ as f64);
            }
            quiet = 0;
        } else if s.abs() < 0.01 * top {
            quiet += 1;
        }
    }
    out
}

fn gaps(at: &[f64]) -> Vec<f64> {
    at.windows(2).map(|w| w[1] - w[0]).collect()
}

// How many drops a pattern takes to come round, to within 2%, or
// none in eight.
fn period(g: &[f64]) -> Option<usize> {
    (1..=8).find(|p| (0..12).all(|k| (g[k] / g[k + p] - 1.0).abs() < 0.02))
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len().max(1) as f64
}

// The pitch over `x`, from its rising zero crossings.
fn pitch(x: &[f64]) -> f64 {
    let ups: Vec<f64> = x
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0)
        .map(|(i, w)| i as f64 + w[0] / (w[0] - w[1]))
        .collect();
    let span = ups[ups.len() - 1] - ups[0];
    (ups.len() - 1) as f64 * HZ as f64 / span
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * (a / b).log2()
}

// Unrest at one of the points the faucet's table is worked out at.
fn point(i: usize) -> f64 {
    100.0 * i as f64 / (TABLE - 1) as f64
}

#[test]
fn nothing_drips_with_no_key_down() {
    let mut runner = set(&[]);
    let p = play(&mut runner, &[], 2.0, 120.0);
    assert!(mono(&p).iter().all(|s| *s == 0.0));
}

#[test]
fn a_struck_key_lets_a_drop_go_at_once() {
    let mut runner = set(&[]);
    let p = play(&mut runner, &[(0.5, [ON, KEY, 100])], 1.0, 120.0);
    let first = onsets(&mono(&p))[0];
    assert!((first - 0.5).abs() < 0.003, "first drop at {first}");
}

#[test]
fn with_no_unrest_the_drops_fall_evenly_on_the_rate() {
    let cases = [
        (120.0, EIGHTH, 0.25),
        (90.0, QUARTER, 60.0 / 90.0),
        (150.0, EIGHTH, 0.2),
    ];
    for (bpm, rate, want) in cases {
        let mut runner = set(&[(UNREST, 0.0), (RATE, rate as f64)]);
        let p = play(&mut runner, &held(KEY), 6.0, bpm);
        let g = gaps(&onsets(&mono(&p)));
        assert!(g.len() > 6, "{bpm}: {} drops", g.len());
        for gap in &g {
            assert!(
                (gap / want - 1.0).abs() < 0.01,
                "{bpm}: a gap of {gap}, not {want}"
            );
        }
    }
}

#[test]
fn every_unrest_keeps_the_rate_on_average() {
    // Whole rounds of a pattern: threes, then pairs.
    let cases = [(10, 24), (24, 24)];
    for (i, n) in cases {
        let mut runner = set(&[(UNREST, point(i)), (RATE, EIGHTH as f64)]);
        let p = play(&mut runner, &held(KEY), 8.0, 120.0);
        let g = gaps(&onsets(&mono(&p)));
        let m = mean(&g[..n]);
        assert!(
            (m / 0.25 - 1.0).abs() < 0.02,
            "unrest {}: {m} on average",
            point(i)
        );
    }
    let mut runner = set(&[(UNREST, 100.0), (RATE, EIGHTH as f64)]);
    let p = play(&mut runner, &held(KEY), 12.0, 120.0);
    let m = mean(&gaps(&onsets(&mono(&p))));
    assert!((m / 0.25 - 1.0).abs() < 0.1, "all unrest: {m} on average");
}

#[test]
fn the_drops_fall_as_the_faucet_says() {
    for i in [10, 16, 24, 38] {
        let u = point(i) / 100.0;
        let model = intervals(u, 12);
        let mut runner = set(&[(UNREST, point(i)), (RATE, EIGHTH as f64)]);
        let p = play(&mut runner, &held(KEY), 6.0, 120.0);
        let heard = gaps(&onsets(&mono(&p)));
        // The same shape, at the scale the Rate sets.
        let scale = mean(&heard[..12]) / mean(&model);
        for (k, (h, m)) in heard.iter().zip(&model).enumerate() {
            assert!(
                (h / (m * scale) - 1.0).abs() < 0.03,
                "unrest {u}, gap {k}: {h} against {}",
                m * scale
            );
        }
    }
}

#[test]
fn a_little_less_water_falls_long_short_short() {
    let mut runner = set(&[(UNREST, point(10))]);
    let p = play(&mut runner, &held(KEY), 6.0, 120.0);
    let g = gaps(&onsets(&mono(&p)));
    for k in 0..12 {
        assert!(
            (g[k] / g[k + 3] - 1.0).abs() < 0.02,
            "threes: {:?}",
            &g[..15]
        );
    }
    assert_eq!(period(&g), Some(3), "threes: {:?}", &g[..15]);
}

#[test]
fn less_again_falls_long_and_short_in_pairs() {
    let mut runner = set(&[(UNREST, point(24))]);
    let p = play(&mut runner, &held(KEY), 6.0, 120.0);
    let g = gaps(&onsets(&mono(&p)));
    for k in 0..12 {
        let (a, b) = (g[k].max(g[k + 1]), g[k].min(g[k + 1]));
        // A dotted note and the short one after it, near enough.
        assert!(a / b > 2.5 && a / b < 3.5, "pairs: {:?}", &g[..14]);
        assert!(
            (g[k] / g[k + 2] - 1.0).abs() < 0.02,
            "pairs: {:?}",
            &g[..14]
        );
    }
}

#[test]
fn where_it_breaks_no_pattern_comes_round_again() {
    let mut runner = set(&[(UNREST, point(16))]);
    let p = play(&mut runner, &held(KEY), 10.0, 120.0);
    let g = gaps(&onsets(&mono(&p)));
    assert!(g.len() > 30);
    for period in 1..=8 {
        let all_back = (0..20).all(|k| (g[k] / g[k + period] - 1.0).abs() < 0.02);
        assert!(!all_back, "it comes round every {period}: {:?}", &g[..30]);
    }
}

#[test]
fn less_water_is_more_unrest() {
    assert!(flow(0.0) > flow(0.5) && flow(0.5) > flow(1.0));
}

#[test]
fn a_harder_key_drips_with_more_unrest_by_touch() {
    let pattern = |touch: f64, velocity: u8| {
        let mut runner = set(&[(UNREST, 30.0), (TOUCH, touch)]);
        let p = play(&mut runner, &[(0.0, [ON, KEY, velocity])], 6.0, 120.0);
        period(&gaps(&onsets(&mono(&p))))
    };
    // Unrest 30% falls in threes; a hard key at full Touch, in pairs.
    assert_eq!(pattern(100.0, 127), Some(2));
    assert_eq!(pattern(100.0, 40), Some(3));
    assert_eq!(pattern(0.0, 127), Some(3));
}

#[test]
fn each_drop_sounds_the_key() {
    let mut runner = set(&[(RING, 300.0), (UNREST, 0.0)]);
    let p = play(&mut runner, &held(KEY), 0.2, 120.0);
    let x = mono(&p);
    let got = pitch(&x[480..4800]);
    assert!(cents(got, KEY_HZ).abs() < 3.0, "{got} Hz");
}

#[test]
fn a_bigger_drop_sounds_lower_by_give() {
    let first_two = |give: f64| {
        let mut runner = set(&[(RING, 60.0), (UNREST, point(24)), (GIVE, give)]);
        let p = play(&mut runner, &held(KEY), 3.0, 120.0);
        let x = mono(&p);
        let at = onsets(&x);
        let of = |t: f64| {
            let i = (t * HZ as f64) as usize + 48;
            pitch(&x[i..i + 1440])
        };
        (of(at[2]), of(at[3]))
    };
    let (a, b) = first_two(0.0);
    assert!(cents(a, b).abs() < 2.0, "{a} and {b} with no Give");
    let (a, b) = first_two(200.0);
    assert!(cents(a, b).abs() > 20.0, "{a} and {b} with all Give");
}

#[test]
fn rise_bends_each_drop_up_as_it_rings() {
    let mut runner = set(&[(RING, 400.0), (UNREST, 0.0), (RISE, 12.0)]);
    let p = play(&mut runner, &held(KEY), 0.2, 120.0);
    let x = mono(&p);
    let early = pitch(&x[48..960]);
    let late = pitch(&x[6000..7900]);
    assert!(cents(late, early) > 300.0, "{early} then {late}");
}

#[test]
fn letting_go_stops_the_dripping() {
    let notes = [(0.0, [ON, KEY, 100]), (1.0, [OFF, KEY, 0])];
    let mut runner = set(&[(UNREST, 0.0)]);
    let p = play(&mut runner, &notes, 3.0, 120.0);
    let at = onsets(&mono(&p));
    assert!(at.iter().all(|t| *t < 1.01), "drops after the key: {at:?}");
    assert!(at.len() >= 4);
}

#[test]
fn apart_sets_each_key_dripping_at_a_pace_of_its_own() {
    let drops = |apart: f64| {
        let chord = [(0.0, [ON, 60, 100]), (0.0, [ON, 67, 100])];
        let mut runner = set(&[(UNREST, 0.0), (APART, apart)]);
        let p = play(&mut runner, &chord, 4.0, 120.0);
        onsets(&mono(&p)).len()
    };
    let together = drops(0.0);
    let apart = drops(10.0);
    assert!(together <= 17, "{together} drops together");
    assert!(
        apart >= together + 8,
        "{apart} drops apart, {together} together"
    );
}

#[test]
fn width_spreads_the_keys_low_to_the_left() {
    let lean = |width: f64, key: u8| {
        let mut runner = set(&[(UNREST, 0.0), (WIDTH, width), (RING, 200.0)]);
        let p = play(&mut runner, &held(key), 1.0, 120.0);
        let e = |x: &[f32]| x.iter().map(|s| (*s as f64).powi(2)).sum::<f64>();
        10.0 * (e(&p.right) / e(&p.left)).log10()
    };
    assert!(lean(100.0, 36) < -6.0);
    assert!(lean(100.0, 96) > 6.0);
    assert!(lean(0.0, 36).abs() < 0.1);
    assert!(lean(0.0, 96).abs() < 0.1);
}

#[test]
fn splash_puts_a_hit_over_the_note() {
    let top = |splash: f64| {
        let mut runner = set(&[(UNREST, 0.0), (SPLASH, splash), (RING, 200.0)]);
        let p = play(&mut runner, &held(48), 0.1, 120.0);
        let x = mono(&p);
        // What changes from one sample to the next, which the note at
        // 130 Hz hardly does.
        x[..240]
            .windows(2)
            .map(|w| (w[1] - w[0]).powi(2))
            .sum::<f64>()
    };
    assert!(
        top(100.0) > 20.0 * top(0.0),
        "{} against {}",
        top(100.0),
        top(0.0)
    );
}

#[test]
fn the_swell_shows_the_drop_hanging_and_nothing_when_no_key_is_down() {
    let mut runner = set(&[(UNREST, 0.0)]);
    let p = play(&mut runner, &held(KEY), 0.4, 120.0);
    assert!(
        p.meters[SWELL] > 0.0 && p.meters[SWELL] <= 1.0,
        "{}",
        p.meters[SWELL]
    );
    let notes = [(0.0, [ON, KEY, 100]), (0.1, [OFF, KEY, 0])];
    let mut runner = set(&[(UNREST, 0.0)]);
    let p = play(&mut runner, &notes, 0.4, 120.0);
    assert_eq!(p.meters[SWELL], 0.0);
}

#[test]
fn the_page_works_the_faucet_out_to_the_same_numbers() {
    // The same numbers are in ui/test.js.
    let cases = [(0.25, [1.548, 0.910, 0.942]), (0.6, [0.872, 2.589, 0.872])];
    for (u, want) in cases {
        let got = intervals(u, 3);
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1e-6, "unrest {u}: {got:?}");
        }
    }
}
