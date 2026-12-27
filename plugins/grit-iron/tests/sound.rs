//! What Grit Iron itself promises: written before the code that keeps
//! each promise.

use grit_iron::{
    ALONE, COARSEST, CRACKLE, FINEST, GRAIN, GRIT, Grit, GritIron, IRON_DRIVE, IRON_MATERIAL, KEY,
    MATCH, MIX, PINNING, Rule, clicks_per_travel, pinned,
};
use kit::{Param, Plugin, Runner};
use kit_dsp::IronShape;
use kit_test::signals;

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<GritIron> {
    let mut runner = Runner::<GritIron>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &GritIron::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// A steady note at `level` and `hz` for `seconds`, faded in over a
// tenth of a second.
fn note(level: f32, hz: f32, seconds: f32) -> Vec<f32> {
    let n = (seconds * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            level * (t / 0.1).min(1.0) * (std::f32::consts::TAU * hz * t).sin()
        })
        .collect()
}

// Renders a mono `input` on both sides after half a second of silence
// to settle the settings, and gives back both sides.
fn both(runner: &mut Runner<GritIron>, input: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let both = vec![input.to_vec(), input.to_vec()];
    runner.render(&both, input.len(), 256)
}

fn through(runner: &mut Runner<GritIron>, input: &[f32]) -> Vec<f32> {
    both(runner, input).remove(0)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<GritIron>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256).remove(0)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

// The last half of `x`, once the fade in is long past.
fn settled(x: &[f32]) -> &[f32] {
    &x[x.len() / 2..]
}

// The grit alone, at its defaults but for `settings`.
fn grit_of(settings: &[(usize, f64)], input: &[f32]) -> f32 {
    let mut all = vec![(ALONE, 1.0), (MIX, 100.0)];
    all.extend_from_slice(settings);
    rms(settled(&through(&mut with(&all), input)))
}

// A core set at the plugin's defaults but for its Drive and Iron.
fn shape(drive: f32, iron: f32) -> IronShape {
    IronShape {
        drive,
        size: 60.0,
        iron,
        ..IronShape::default()
    }
}

#[test]
fn the_walls_wait_until_the_flux_has_pulled_them_past_pinning() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.0, 0.2, 0.3, 0.0),
        (0.0, 0.5, 0.3, 0.2),
        (0.2, -0.5, 0.3, -0.2),
        (0.4, 0.6, 0.3, 0.4),
        (0.4, 1.0, 0.0, 1.0),
        (-0.7, -0.75, 0.1, -0.7),
    ];
    for (wall, flux, pinning, want) in cases {
        let got = pinned(wall, flux, pinning);
        assert!((got - want).abs() < 1e-12, "{wall} {flux} {pinning}: {got}");
    }
}

#[test]
fn grain_runs_from_many_fine_clicks_to_a_few_coarse_ones() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.0, FINEST),
        (1.0, COARSEST),
        (0.5, (FINEST * COARSEST).sqrt()),
        (-1.0, FINEST),
        (2.0, COARSEST),
    ];
    for (grain, want) in cases {
        let got = clicks_per_travel(grain);
        assert!((got - want).abs() / want < 1e-5, "{grain}: {got}");
    }
}

#[test]
fn no_crackle_is_the_core_alone_whatever_the_grit_is_set_to() {
    let input = signals::sung(RATE);
    let plain = through(&mut with(&[(CRACKLE, 0.0)]), &input);
    let other = through(
        &mut with(&[(CRACKLE, 0.0), (PINNING, 0.9), (GRAIN, 100.0)]),
        &input,
    );
    assert_eq!(plain, other);
}

#[test]
fn a_bass_crackles_and_a_treble_as_loud_hardly_does() {
    let bass = grit_of(&[], &note(0.5, 50.0, 1.5));
    let treble = grit_of(&[], &note(0.5, 2000.0, 1.5));
    assert!(bass > 1e-3, "{bass}");
    // Flux is the sound added up, so the treble moves the core forty
    // times less, and that is under the walls' pinning.
    assert!(treble < bass * 0.01, "{bass} {treble}");
}

#[test]
fn a_swing_smaller_than_pinning_frees_nothing() {
    // At Drive 25% a full level note at the core's size swings it one
    // either way, so a 60 Hz note at a fifth swings it a fifth, which
    // is twice the travel of Pinning 0.1 and under Pinning 0.3.
    let quiet = note(0.2, 60.0, 1.5);
    let drive = (IRON_DRIVE, 25.0);
    let held = grit_of(&[drive, (PINNING, 0.3)], &quiet);
    let freed = grit_of(&[drive, (PINNING, 0.05)], &quiet);
    assert_eq!(held, 0.0);
    assert!(freed > 1e-4, "{freed}");
}

// Runs a grit alone over `cycles` of a 50 Hz note at `level` and
// counts its avalanches in `bins` slices of each half cycle, counted
// from where the flux turns. The note is a sine, so its flux is a
// cosine and turns where the sine crosses nought.
fn counted(rule: &Rule, level: f32, bins: usize) -> Vec<u64> {
    let hz = 50.0;
    let mut grit = Grit::new(RATE, 7);
    let half = RATE / hz / 2.0;
    let mut counts = vec![0u64; bins];
    // The flux in the grit is the note added up from its start, so it
    // swings from nought to twice its reach and back: a second to
    // settle as its leak brings it round nought.
    for i in 0..(RATE as usize * 4) {
        let t = i as f32 / RATE;
        let was = grit.fired;
        grit.next(level * (std::f32::consts::TAU * hz * t).sin(), rule);
        if i > RATE as usize * 2 && grit.fired > was {
            let into = (i as f32 % half) / half;
            counts[((into * bins as f32) as usize).min(bins - 1)] += grit.fired - was;
        }
    }
    counts
}

#[test]
fn each_swing_starts_clean_after_the_flux_turns() {
    // A swing of one either way at a pinning of 0.3: the walls hold
    // until the flux has come back 0.6 of its 2, so the first slices
    // of each half cycle after the turn are silent and the middle is
    // not.
    let rule = Rule::new(shape(0.25, 0.0), 0.5, 0.3, 0.4, RATE);
    let level = 50.0 / 60.0;
    let counts = counted(&rule, level, 10);
    // The flux, a cosine, has come back 0.6 of its travel of 2 at a
    // third of the half cycle: (1 - cos(pi t)) = 0.6.
    let holds = (0.4f32.acos() / std::f32::consts::PI * 10.0).floor() as usize;
    assert!(holds >= 3, "{holds}");
    assert!(counts[..holds].iter().all(|&c| c == 0), "held: {counts:?}");
    assert!(counts[5] > 10, "crossing: {counts:?}");
}

#[test]
fn a_full_core_crackles_less_at_the_top_of_its_swing() {
    // Driven hard on steel the core's slope falls away at the ends of
    // its swing, so the walls' last travel before the turn frees far
    // fewer avalanches than the same travel as the flux crosses.
    let rule = Rule::new(shape(1.0, 1.0), 0.5, 0.05, 0.0, RATE);
    let counts = counted(&rule, 50.0 / 60.0, 20);
    // Per unit of the flux's travel: a cosine moves fastest at the
    // crossing, so weigh each slice by how far the flux went in it.
    let travel = |bin: usize| {
        let at = |b: f32| (std::f32::consts::PI * b / 20.0).cos();
        (at(bin as f32) - at(bin as f32 + 1.0)).abs()
    };
    let crossing = counts[10] as f32 / travel(10);
    let top = counts[19] as f32 / travel(19);
    assert!(top < crossing * 0.5, "{counts:?}");
}

#[test]
fn grain_trades_how_many_clicks_for_how_big_at_the_same_loudness() {
    let input = note(0.5, 50.0, 2.0);
    let fine = grit_of(&[(GRAIN, 0.0)], &input);
    let coarse = grit_of(&[(GRAIN, 100.0)], &input);
    let db = 20.0 * (coarse / fine).log10();
    assert!(db.abs() < 4.0, "{fine} {coarse} {db} dB");
    let count = |grain| {
        let rule = Rule::new(shape(0.5, 0.0), 0.5, 0.3, grain, RATE);
        counted(&rule, 0.5, 1).iter().sum::<u64>()
    };
    assert!(
        count(0.0) > count(1.0) * 50,
        "{} {}",
        count(0.0),
        count(1.0)
    );
}

#[test]
fn more_crackle_is_louder_grit() {
    let input = note(0.5, 50.0, 1.5);
    let some = grit_of(&[(CRACKLE, 25.0)], &input);
    let more = grit_of(&[(CRACKLE, 100.0)], &input);
    assert!(more > some * 4.0, "{some} {more}");
}

#[test]
fn the_grit_is_added_to_the_core_and_not_in_place_of_it() {
    let input = note(0.5, 50.0, 1.5);
    let core = rms(settled(&through(&mut with(&[(CRACKLE, 0.0)]), &input)));
    let gritty = rms(settled(&through(&mut with(&[]), &input)));
    let grit = grit_of(&[], &input);
    assert!(grit > 1e-3, "{grit}");
    // Grit and note are unrelated, so their powers add.
    let want = (core * core + grit * grit).sqrt();
    assert!(
        (gritty - want).abs() < want * 0.05,
        "{core} {grit} {gritty}"
    );
}

#[test]
fn each_side_crackles_on_its_own() {
    let out = both(&mut with(&[(ALONE, 1.0)]), &note(0.5, 50.0, 1.5));
    let (left, right) = (settled(&out[0]), settled(&out[1]));
    let dot: f32 = left.iter().zip(right).map(|(a, b)| a * b).sum();
    let alike = dot / (rms(left) * rms(right) * left.len() as f32);
    assert!(alike.abs() < 0.3, "{alike}");
}

#[test]
fn the_meter_reads_the_grit() {
    let mut runner = with(&[]);
    through(&mut runner, &note(0.5, 50.0, 1.0));
    assert!(runner.meters()[GRIT] > 0.2, "{}", runner.meters()[GRIT]);
    let mut quiet = with(&[]);
    through(&mut quiet, &vec![0.0; SECOND]);
    assert_eq!(quiet.meters()[GRIT], 0.0);
}

#[test]
fn the_sidechain_fills_the_core_when_on_and_is_unheard_when_off() {
    let bass = note(0.5, 50.0, 1.5);
    let hat = note(0.3, 6000.0, 1.5);
    let grit = |on: f64, key: &[f32]| {
        let mut runner = with(&[(ALONE, 1.0), (KEY, on)]);
        rms(settled(&keyed(&mut runner, &hat, key)))
    };
    assert!(grit(1.0, &bass) > 1e-3, "{}", grit(1.0, &bass));
    assert!(grit(0.0, &bass) < 1e-5, "{}", grit(0.0, &bass));
    // On and routed nothing, nothing fills the core.
    assert!(grit(1.0, &vec![0.0; bass.len()]) < 1e-6);
}

#[test]
fn steel_crackles_differently_from_nickel() {
    let input = note(0.5, 50.0, 1.5);
    let nickel = through(&mut with(&[(ALONE, 1.0), (IRON_DRIVE, 100.0)]), &input);
    let steel = through(
        &mut with(&[(ALONE, 1.0), (IRON_DRIVE, 100.0), (IRON_MATERIAL, 100.0)]),
        &input,
    );
    assert_ne!(nickel, steel);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let loud = |x: &[f32]| signals::loudness(RATE, [x, x]);
    let input = note(0.5, 50.0, 2.0);
    let level_in = loud(settled(&input));
    let out = through(&mut with(&[(MATCH, 1.0), (IRON_DRIVE, 100.0)]), &input);
    let db = 20.0 * (loud(settled(&out)) / level_in).log10();
    assert!(db.abs() < 1.0, "{db} dB");
}

#[test]
fn it_renders_the_same_twice() {
    let input = note(0.5, 50.0, 1.0);
    let a = through(&mut with(&[]), &input);
    let b = through(&mut with(&[]), &input);
    assert_eq!(a, b);
}
