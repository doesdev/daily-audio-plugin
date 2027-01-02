//! What each step has of its own, whatever is in it: on or off, a Mix
//! by band, its loudness matched, a trim, and to be heard alone.

use kit_chain::plan::{Joint, LANES, Place, Plan, Seated};
use kit_chain::stage::{Plays, Song};
use kit_chain::worn::{Levers, Wear, Worn};
use kit_dsp::BandMix;
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;
const QUIET: [f32; BLOCK] = [0.0; BLOCK];

// So late, and then whatever it does.
struct Does<F> {
    kept: VecDeque<[f32; 2]>,
    does: F,
}

impl<F: FnMut(f32) -> f32 + Send> Plays for Does<F> {
    fn play(&mut self, [l, r]: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        for (l, r) in l.iter_mut().zip(r) {
            self.kept.push_back([*l, *r]);
            let [a, b] = self.kept.pop_front().unwrap_or_default();
            (*l, *r) = ((self.does)(a), (self.does)(b));
        }
    }
}

fn plain() -> Wear {
    Wear {
        on: true,
        matched: false,
        trim: 0.0,
        mix: BandMix::plain(1.0),
        notes: true,
    }
}

fn worn(
    late: usize,
    wear: Wear,
    does: impl FnMut(f32) -> f32 + Send + 'static,
) -> (Worn, Arc<Levers>) {
    let kept = VecDeque::from(vec![[0.0; 2]; late]);
    let levers = Arc::new(Levers::new(wear));
    let plays = Box::new(Does { kept, does });
    (Worn::new(RATE, plays, late, levers.clone(), BLOCK), levers)
}

fn tone(i: usize) -> f32 {
    0.3 * ((i % 4800) as f32 * 110.0 / RATE * std::f32::consts::TAU).sin()
        + 0.1 * ((i % 4800) as f32 * 5000.0 / RATE * std::f32::consts::TAU).sin()
}

// What comes out on the left of the samples from `at` on. The right is
// given the same the other way up.
fn play(step: &mut Worn, at: usize, n: usize) -> Vec<f32> {
    let mut out = Vec::new();
    for from in (at..at + n).step_by(BLOCK) {
        let mut l: Vec<f32> = (from..from + BLOCK).map(tone).collect();
        let mut r: Vec<f32> = l.iter().map(|x| -x).collect();
        step.play([&mut l, &mut r], [&QUIET; 2], &Song::default());
        out.extend(l);
    }
    out
}

fn loud(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

fn furthest(a: &[f32], b: impl Fn(usize) -> f32) -> f32 {
    let off = a.iter().enumerate().map(|(i, x)| (x - b(i)).abs());
    off.fold(0.0, f32::max)
}

#[test]
fn on_with_nothing_else_set_it_is_the_plugin_itself() {
    let (mut step, _) = worn(100, plain(), |x| x * x * 2.0);
    assert_eq!(step.late(), 100);
    let out = play(&mut step, 0, 9600);
    for (i, y) in out.iter().enumerate().skip(100) {
        let x = tone(i - 100);
        // The mix is worked as the dry sound and what differs from it,
        // which may round the last bit.
        assert!((y - x * x * 2.0).abs() < 1e-7, "{i}");
    }
}

#[test]
fn off_it_is_what_came_in_as_late_as_ever() {
    for late in [0, 100] {
        for count in [1, 3] {
            let mix = BandMix {
                count,
                borders: [300.0, 3000.0, 0.0, 0.0, 0.0],
                mixes: [0.4; 6],
                at_once: false,
            };
            let wear = Wear {
                on: false,
                matched: true,
                trim: 9.0,
                mix,
                notes: true,
            };
            let (mut step, _) = worn(late, wear, |x| x * 8.0);
            let late = step.late();
            let out = play(&mut step, 0, 9600);
            for (i, y) in out.iter().enumerate().skip(late) {
                assert_eq!(*y, tone(i - late), "{late} late, {count} bands, {i}");
            }
        }
    }
}

#[test]
fn its_mix_lines_up_with_what_came_in_however_late_it_is() {
    // A plugin that only waits is no change at any mix.
    let by_band = BandMix {
        count: 2,
        borders: [500.0, 0.0, 0.0, 0.0, 0.0],
        mixes: [1.0, 0.25, 0.0, 0.0, 0.0, 0.0],
        at_once: false,
    };
    for mix in [BandMix::plain(0.5), by_band] {
        let (mut step, _) = worn(77, Wear { mix, ..plain() }, |x| x);
        let late = step.late();
        assert!(late >= 77);
        let out = play(&mut step, 0, 9600);
        let off = furthest(&out[late..], tone);
        assert!(off < 1e-6, "{off}");
    }
    // With no latency it is as late as the plugin and no later, and as loud,
    // with its phase turned.
    let mix = BandMix {
        at_once: true,
        ..by_band
    };
    let (mut step, _) = worn(77, Wear { mix, ..plain() }, |x| x);
    assert_eq!(step.late(), 77);
    let out = play(&mut step, 0, 9600);
    let went = loud(&(4800..9600).map(tone).collect::<Vec<_>>());
    assert!((loud(&out[4800..]) / went - 1.0).abs() < 0.01);
    let mix = BandMix::plain(0.5);
    let (mut step, _) = worn(77, Wear { mix, ..plain() }, |x| x * 3.0);
    let out = play(&mut step, 0, 9600);
    let off = furthest(&out[77..], |i| tone(i) * 2.0);
    assert!(off < 1e-6, "{off}");
}

#[test]
fn matched_it_is_as_loud_as_what_came_in_and_the_trim_is_on_top() {
    for (gain, trim) in [(4.0, 0.0), (0.2, 0.0), (4.0, -6.0), (0.2, 6.0)] {
        let wear = Wear {
            matched: true,
            trim,
            ..plain()
        };
        let (mut step, _) = worn(30, wear, move |x| x * gain);
        play(&mut step, 0, 144_000);
        let out = loud(&play(&mut step, 144_000, 9600));
        let went = loud(&(0..9600).map(tone).collect::<Vec<_>>());
        let off = 20.0 * (out / went).log10() - trim;
        assert!(off.abs() < 0.1, "{gain} times, {trim} dB: {off} dB off");
    }
}

#[test]
fn whatever_is_turned_while_it_plays_nothing_jumps() {
    let steepest = |sound: &[f32]| {
        let steps = sound.windows(2).map(|w| (w[1] - w[0]).abs());
        steps.fold(0.0, f32::max)
    };
    let loudest = Wear {
        trim: 6.0,
        ..plain()
    };
    let changes = [
        (
            "off",
            Wear {
                on: false,
                ..plain()
            },
        ),
        (
            "half",
            Wear {
                mix: BandMix::plain(0.5),
                ..plain()
            },
        ),
        ("trimmed", loudest),
        (
            "matched",
            Wear {
                matched: true,
                ..plain()
            },
        ),
    ];
    for (what, wear) in changes {
        let (mut step, levers) = worn(10, plain(), |x| x * 2.0);
        play(&mut step, 0, 4800);
        levers.set(wear);
        let there = steepest(&play(&mut step, 4800, 48_000));
        levers.set(plain());
        let back = steepest(&play(&mut step, 52_800, 48_000));
        // No steeper than the loudest of it is when nothing is turned.
        let most = 2.0 * 2.0 * steepest(&(0..4800).map(tone).collect::<Vec<_>>());
        let most = if what == "trimmed" {
            most
        } else {
            most / 2.0 * 1.02
        };
        assert!(
            there.max(back) < most,
            "{what}: {there} and {back} over {most}"
        );
    }
}

#[test]
fn a_plugin_that_goes_wrong_is_left_out_and_says_so_until_tried_again() {
    for wrong in [f32::NAN, f32::INFINITY, -200.0] {
        let mut n = 0;
        let (mut step, levers) = worn(16, plain(), move |x| {
            n += 1;
            if n == 6000 { wrong } else { x * 0.5 }
        });
        play(&mut step, 0, 1920);
        assert!(!levers.is_out(), "{wrong}");
        let out = play(&mut step, 1920, 4800);
        assert!(
            out.iter().all(|x| x.is_finite() && x.abs() < 1.0),
            "{wrong}"
        );
        assert!(levers.is_out(), "{wrong}");
        let out = play(&mut step, 6720, 4800);
        assert_eq!(furthest(&out, |i| tone(6720 + i - 16)), 0.0, "{wrong}");

        levers.try_again();
        play(&mut step, 11_520, 48_000);
        let out = play(&mut step, 59_520, 4800);
        assert!(!levers.is_out(), "{wrong}");
        let off = furthest(&out, |i| 0.5 * tone(59_520 + i - 16));
        assert!(off < 1e-7, "{wrong}: {off}");
    }
}

// An instrument that plays ones on its own and twos down the third lane.
struct Two([f32; 64]);

impl Plays for Two {
    fn play(&mut self, sound: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        sound.into_iter().for_each(|ch| ch.fill(1.0));
    }

    fn apart(&self, lane: usize) -> Option<[&[f32]; 2]> {
        (lane == 2).then_some([&self.0; 2])
    }
}

#[test]
fn what_goes_down_a_lane_is_turned_mixed_and_rested_with_the_rest_of_it() {
    let banded = BandMix {
        count: 2,
        mixes: [0.25; kit_dsp::MOST_BANDS],
        ..BandMix::plain(1.0)
    };
    let quarter = 20.0 * 0.25f32.log10();
    let cases = [
        ("as it comes", Wear::default(), 1.0),
        (
            "turned down",
            Wear {
                trim: quarter,
                ..Wear::default()
            },
            0.25,
        ),
        (
            "half of it",
            Wear {
                mix: BandMix::plain(0.5),
                ..Wear::default()
            },
            0.5,
        ),
        (
            "a mix by band",
            Wear {
                mix: banded,
                ..Wear::default()
            },
            0.25,
        ),
        (
            "off",
            Wear {
                on: false,
                ..Wear::default()
            },
            0.0,
        ),
    ];
    for (what, wear, much) in cases {
        let levers = Arc::new(Levers::new(wear));
        let step = Worn::new(48_000.0, Box::new(Two([2.0; 64])), 0, levers.clone(), 64);
        let mut step = step.adding(LANES - 1);
        let mut play = |blocks: usize| {
            let mut last = [0.0; 2];
            for _ in 0..blocks {
                let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
                step.play([&mut l, &mut r], [&[0.0; 64]; 2], &Song::default());
                assert!(step.apart(1).is_none(), "{what}: nothing goes there");
                last = [l[63], step.apart(2).map_or(0.0, |[l, _]| l[63])];
            }
            last
        };
        let [main, lane] = play(400);
        assert!((main - much).abs() < 1e-3, "{what}: {main}");
        assert!((lane - 2.0 * much).abs() < 2e-3, "{what}: {lane}");
    }
}

// Goes wrong down a lane alone.
struct Wrong([f32; 64]);

impl Plays for Wrong {
    fn play(&mut self, sound: [&mut [f32]; 2], _: [&[f32]; 2], _: &Song) {
        sound.into_iter().for_each(|ch| ch.fill(1.0));
    }

    fn apart(&self, lane: usize) -> Option<[&[f32]; 2]> {
        (lane == 1).then_some([&self.0; 2])
    }
}

#[test]
fn one_that_goes_wrong_in_a_lane_alone_is_left_out_whole() {
    for bad in [f32::NAN, f32::INFINITY, 1e9] {
        let levers = Arc::new(Levers::new(Wear::default()));
        let mut sound = [0.5; 64];
        sound[20] = bad;
        let step = Worn::new(48_000.0, Box::new(Wrong(sound)), 0, levers.clone(), 64);
        let mut step = step.adding(LANES - 1);
        for _ in 0..200 {
            let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
            step.play([&mut l, &mut r], [&[0.0; 64]; 2], &Song::default());
            let lane = step
                .apart(1)
                .map_or([0.0; 64], |[l, _]| l.try_into().unwrap());
            assert!(l.iter().chain(&lane).all(|x| x.abs() <= 1.0), "{bad}");
        }
        assert!(levers.is_out(), "{bad}");
    }
}

#[test]
fn a_step_heard_alone_is_as_late_as_the_whole() {
    let lates = [Some(5), Some(40), Some(7)];
    let seated = std::array::from_fn(|seat| Seated {
        late: lates.get(seat).copied().flatten(),
        ..Seated::default()
    });
    let places = [Place::Step(0), Place::Alike(vec![vec![1], vec![2]])];
    let plan = Plan::of(&places, &seated, 60);
    for (seat, back) in [(0, 55), (1, 15), (2, 48)] {
        let alone = plan.alone(seat, &seated[seat]);
        assert!(alone.runs_as(&plan));
        assert_eq!(alone.late, 60);
        let [tap] = alone.gives[..] else {
            panic!("one sound");
        };
        assert_eq!(
            (tap.from, tap.back, tap.gain),
            (Joint::After(seat), back, 1.0)
        );
    }
    assert_eq!(plan.alone(9, &seated[9]), plan, "nobody is there");
}
