//! What Hindsight itself promises: written before the code that keeps
//! each promise.
//!
//! The sounds are made: a chord, a held bass note, and kicks and
//! snares, squeezed together by a compressor as a master chain would
//! squeeze them. The hits as they were before the compressor are the
//! first key and the bass note as it was is the second, so what the
//! chain did to each is known to the sample.

use hindsight::{
    ABOVE, BACK, EDGE, HEAR, HEAR_FOUND, HEAR_REST, HEAR_SENT, Hindsight, LAG, LEVEL, MATCH,
    METERS_PER_KEY, MORE, PER_KEY, READS, READS_AS_STRIKES, THERE, lag_read, lag_told, more_read,
    more_told,
};
use hindsight::{PLAYED, RENDER};
use kit::{Param, Plugin, Runner};
use kit_dsp::Svf;

const RATE: f32 = 48_000.0;
const LONG: usize = 6 * RATE as usize;
// By when the keys have been found: what is measured is after this.
const LEARNT: usize = 5 * RATE as usize / 2;
// The second key's settings.
const SECOND: usize = PER_KEY;

fn db(ratio: f64) -> f64 {
    10.0 * ratio.max(1e-30).log10()
}

fn energy(x: &[f32]) -> f64 {
    x.iter().map(|s| *s as f64 * *s as f64).sum()
}

fn rms_db(x: &[f32]) -> f64 {
    db(energy(x) / x.len().max(1) as f64)
}

// How much of `x` goes with `with`: one where `x` holds all of it.
fn share(x: &[f32], with: &[f32]) -> f64 {
    let dot: f64 = x.iter().zip(with).map(|(a, b)| *a as f64 * *b as f64).sum();
    dot / energy(with)
}

fn sum(parts: &[&[f32]]) -> Vec<f32> {
    (0..parts[0].len())
        .map(|i| parts.iter().map(|p| p[i]).sum())
        .collect()
}

fn less(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(a, b)| a - b).collect()
}

// A sound `late` samples on, the same length.
fn later(x: &[f32], late: usize) -> Vec<f32> {
    (0..x.len())
        .map(|i| if i >= late { x[i - late] } else { 0.0 })
        .collect()
}

// Only what is over `hz` of a sound, or only what is under it.
fn over(x: &[f32], hz: f32) -> Vec<f32> {
    let mut filter = Svf::new(RATE);
    filter.set(hz, 0.707);
    x.iter().map(|s| filter.next(*s).high).collect()
}

fn under(x: &[f32], hz: f32) -> Vec<f32> {
    let mut filter = Svf::new(RATE);
    filter.set(hz, 0.707);
    x.iter().map(|s| filter.next(*s).low).collect()
}

// What a master chain is given and what it makes of it.
struct Made {
    // Each thing as it sits in the mix, after the chain.
    chord: Vec<f32>,
    bass: Vec<f32>,
    hits: Vec<f32>,
    mix: Vec<f32>,
    // The two buses as they were sent: before the chain.
    hits_sent: Vec<f32>,
    bass_sent: Vec<f32>,
    // The chain's gain, and where each kick and each snare starts.
    gain: Vec<f32>,
    kicks: Vec<usize>,
    snares: Vec<usize>,
}

// A chord, a bass note, a kick every 0.6 s and a snare between each
// pair, through a compressor: four to one over a threshold the chord
// and the bass sit a little over and the hits well over, 1 ms to bite
// and 80 ms to let go. So it holds everything down a little all the
// time and the hits a good deal more, as a master chain does. A compressor is one
// gain on the whole mix, so each thing by that gain is its share of
// the mix.
fn made() -> Made {
    let tone = |hz: f64, level: f64, i: usize| {
        (level * (2.0 * std::f64::consts::PI * hz * i as f64 / RATE as f64).sin()) as f32
    };
    let chord: Vec<f32> = (0..LONG)
        .map(|i| {
            [220.0, 277.18, 329.63, 880.0]
                .iter()
                .map(|hz| tone(*hz, 0.06, i))
                .sum()
        })
        .collect();
    let bass_sent: Vec<f32> = (0..LONG)
        .map(|i| tone(55.0, 0.25, i) + tone(110.0, 0.08, i))
        .collect();
    let mut seed = 0x2545_F491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let mut hits_sent = vec![0.0f32; LONG];
    let (mut kicks, mut snares) = (Vec::new(), Vec::new());
    let every = (0.6 * RATE) as usize;
    let mut at = (0.25 * RATE) as usize;
    while at + every < LONG {
        kicks.push(at);
        // A kick: a note falling from 150 Hz to 50, dying over 40 ms,
        // with 2 ms of click on its front.
        let mut turn = 0.0f64;
        for i in 0..(0.3 * RATE) as usize {
            let t = i as f64 / RATE as f64;
            turn += 2.0 * std::f64::consts::PI * (50.0 + 100.0 * (-t / 0.02).exp()) / RATE as f64;
            let click = 0.3 * noise() as f64 * (-t / 0.0007).exp();
            hits_sent[at + i] += (turn.sin() * (-t / 0.04).exp() + click) as f32;
        }
        // A snare: noise dying over 25 ms.
        let snare = at + every / 2;
        snares.push(snare);
        for i in 0..(0.2 * RATE) as usize {
            let t = i as f64 / RATE as f64;
            hits_sent[snare + i] += 0.5 * noise() * (-t / 0.025).exp() as f32;
        }
        at += every;
    }
    let pace = |ms: f64| (-1.0 / (ms * 0.001 * RATE as f64)).exp();
    let (bites, lets_go, threshold) = (pace(1.0), pace(80.0), 0.35f64);
    let mut level = 0.0f64;
    let gain: Vec<f32> = (0..LONG)
        .map(|i| {
            let now = (chord[i] + bass_sent[i] + hits_sent[i]).abs() as f64;
            let pace = if now > level { bites } else { lets_go };
            level = pace * level + (1.0 - pace) * now;
            (level / threshold).max(1.0).powf(-0.75) as f32
        })
        .collect();
    let through = |x: &[f32]| -> Vec<f32> { x.iter().zip(&gain).map(|(x, g)| x * g).collect() };
    let (chord, bass, hits) = (through(&chord), through(&bass_sent), through(&hits_sent));
    Made {
        mix: sum(&[&chord, &bass, &hits]),
        chord,
        bass,
        hits,
        hits_sent,
        bass_sent,
        gain,
        kicks,
        snares,
    }
}

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Hindsight> {
    let mut runner = Runner::<Hindsight>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Hindsight::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// The left side of what comes out for a mix and its two keys, the
// same on both sides, and how late it is.
fn heard(runner: &mut Runner<Hindsight>, mix: &[f32], keys: [&[f32]; 2]) -> (Vec<f32>, usize) {
    let input: Vec<Vec<f32>> = [mix, mix, keys[0], keys[0], keys[1], keys[1]]
        .iter()
        .map(|x| x.to_vec())
        .collect();
    let out = runner.render(&input, mix.len(), 256).remove(0);
    (out, runner.latency() as usize)
}

// How many dB more the chain takes off the 20 ms from `at` than off
// the 90 ms before it, where the last hit has died and it has let go.
fn taken(m: &Made, at: usize) -> f64 {
    let (long, before) = ((0.02 * RATE) as usize, (0.09 * RATE) as usize);
    db(energy(&m.gain[at - before..at]) / before as f64)
        - db(energy(&m.gain[at..at + long]) / long as f64)
}

// What the chain took off the first 20 ms of each of `starts`, in dB,
// and how much louder than in the mix the hits in `hits_out` are
// there.
fn taken_and_back(m: &Made, hits_out: &[f32], late: usize, starts: &[usize]) -> (f64, f64) {
    let long = (0.02 * RATE) as usize;
    let (mut took, mut back, mut n) = (0.0, 0.0, 0.0);
    for at in starts.iter().copied().filter(|at| *at >= LEARNT) {
        took += taken(m, at);
        back += db(energy(&hits_out[at + late..at + late + long]) / energy(&m.hits[at..at + long]));
        n += 1.0;
    }
    (took / n, back / n)
}

// A tenth of a second ending 10 ms before each kick: the hit before
// has died and the chain has let go. A key as found starts a few
// milliseconds before the hit itself, since the bands it is found in
// ring as far before a hit as after it, so the last 10 ms are left
// out.
fn between(m: &Made, x: &[f32], late: usize) -> Vec<f32> {
    let (long, clear) = ((0.1 * RATE) as usize, (0.01 * RATE) as usize);
    m.kicks
        .iter()
        .filter(|at| **at >= LEARNT)
        .flat_map(|at| x[at + late - clear - long..at + late - clear].to_vec())
        .collect()
}

#[test]
fn at_rest_what_goes_out_is_what_came_in_and_it_says_how_late() {
    let m = made();
    let mut runner = with(&[]);
    let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
    assert!(
        late > 0,
        "it finds the keys in the mix, which takes waiting"
    );
    let was = later(&m.mix, late);
    let worst = out
        .iter()
        .zip(&was)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "at rest it is {worst} off the mix");
}

#[test]
fn back_gives_the_hits_again_what_the_chain_took_off_them_and_touches_nothing_else() {
    let m = made();
    let rest = sum(&[&m.chord, &m.bass]);
    let mut gave = Vec::new();
    for back in [0.0, 50.0, 100.0, 150.0] {
        let mut runner = with(&[(BACK, back)]);
        let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
        let hits_out = less(&out, &later(&rest, late));
        let (taken, given) = taken_and_back(&m, &hits_out, late, &m.kicks);
        gave.push((back, taken, given));
        // Where no hit is sounding, nothing is changed.
        let moved = less(&out, &later(&m.mix, late));
        let quiet = rms_db(&between(&m, &moved, late)) - rms_db(&between(&m, &m.mix, 0));
        assert!(
            quiet <= -40.0,
            "Back {back}: between the hits it is {quiet} dB off the mix"
        );
    }
    let (_, taken, none) = gave[0];
    assert!(
        taken >= 3.0,
        "the chain takes {taken} dB off the kicks: not enough to test"
    );
    assert!(none.abs() < 0.01, "at no Back the kicks are {none} dB off");
    let (_, _, whole) = gave[2];
    // At 100 a kick is given most of what it lost, and not more: the
    // chain took 4.5 dB off the first 20 ms of each and it is given
    // 4.3. At 50, 2.1; at 150, 6.5.
    assert!(
        whole >= 0.6 * taken && whole <= 1.15 * taken,
        "the chain took {taken} dB and Back at 100 gave {whole} dB"
    );
    // Half gives about half of that, and past 100 it gives more.
    let (_, _, half) = gave[1];
    assert!(
        (half / whole - 0.5).abs() <= 0.15,
        "Back at 50 gave {half} dB against {whole} dB at 100"
    );
    let (_, _, over) = gave[3];
    assert!(
        over >= 1.3 * whole,
        "Back at 150 gave {over} dB against {whole} dB"
    );
}

#[test]
fn back_on_the_bass_fills_the_dip_under_each_kick_and_leaves_the_kick() {
    let m = made();
    let mut runner = with(&[(SECOND + BACK, 100.0)]);
    let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
    // What the output holds of the bass in the 20 ms from each kick,
    // against the bass as the chain left it: 4.2 dB of the 4.5 it
    // was pulled down, and the kick's top not moved at all.
    let long = (0.02 * RATE) as usize;
    let (mut took, mut back, mut kick, mut n) = (0.0, 0.0, 0.0, 0.0);
    // The kick's top, well clear of the bass: over 2 kHz.
    let (top_now, top_was) = (over(&out, 2000.0), over(&m.mix, 2000.0));
    for at in m.kicks.iter().copied().filter(|at| *at >= LEARNT) {
        // Only the bass is asked for, so what was added to the mix
        // is all bass: how much of the bass as the chain left it.
        let bass = &m.bass[at..at + long];
        let added = less(&out[at + late..at + late + long], &m.mix[at..at + long]);
        took += taken(&m, at);
        back += 20.0 * (1.0 + share(&added, bass)).max(1e-9).log10();
        kick += db(energy(&top_now[at + late..at + late + long]) / energy(&top_was[at..at + long]));
        n += 1.0;
    }
    let (taken, back, kick) = (took / n, back / n, kick / n);
    assert!(
        back >= 0.5 * taken && back <= 1.2 * taken,
        "the chain took {taken} dB off the bass under a kick and Back gave {back} dB"
    );
    assert!(
        kick.abs() <= 0.5,
        "the kick's top moved {kick} dB with the bass's Back"
    );
}

#[test]
fn edge_lifts_the_top_of_the_hits_and_not_their_body_nor_what_is_between_them() {
    let m = made();
    let rest = sum(&[&m.chord, &m.bass]);
    let mut runner = with(&[(EDGE, 6.0), (ABOVE, 4.0)]);
    let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
    let hits_out = less(&out, &later(&rest, late));
    let long = (0.005 * RATE) as usize;
    let (mut top, mut body, mut n) = (0.0, 0.0, 0.0);
    let starts = m.kicks.iter().chain(&m.snares).copied();
    let tops = (over(&hits_out, 9000.0), over(&m.hits, 9000.0));
    let bodies = (under(&hits_out, 400.0), under(&m.hits, 400.0));
    for at in starts.filter(|at| *at >= LEARNT) {
        let of = |(now, was): &(Vec<f32>, Vec<f32>)| {
            db(energy(&now[at + late..at + late + long]) / energy(&was[at..at + long]))
        };
        top += of(&tops);
        body += of(&bodies);
        n += 1.0;
    }
    // 5.7 dB over 9 kHz and 0.02 dB under 400 Hz.
    let (top, body) = (top / n, body / n);
    assert!(
        (top - 6.0).abs() <= 1.5,
        "Edge at 6 dB lifted the first 5 ms of the hits {top} dB over 9 kHz"
    );
    assert!(body.abs() <= 0.5, "and moved them {body} dB under 400 Hz");
    let moved = less(&out, &later(&m.mix, late));
    let quiet = rms_db(&between(&m, &moved, late)) - rms_db(&between(&m, &m.mix, 0));
    assert!(
        quiet <= -40.0,
        "between the hits it is {quiet} dB off the mix"
    );
}

#[test]
fn a_bus_that_only_holds_notes_has_no_edge_to_lift() {
    let m = made();
    let mut runner = with(&[(SECOND + EDGE, 12.0), (SECOND + ABOVE, 1.0)]);
    let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
    let moved = less(&out, &later(&m.mix, late));
    let off = rms_db(&moved[LEARNT..]) - rms_db(&m.mix[LEARNT..]);
    assert!(off <= -40.0, "Edge on a held note moved the mix: {off} dB");
}

#[test]
fn level_turns_one_bus_down_where_it_sits_and_leaves_the_rest() {
    let m = made();
    let mut runner = with(&[(SECOND + LEVEL, -6.0)]);
    let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
    let out = &out[LEARNT + late..];
    let n = out.len();
    let bass = 20.0 * share(out, &m.bass[LEARNT..LEARNT + n]).log10();
    let chord = 20.0 * share(out, &m.chord[LEARNT..LEARNT + n]).log10();
    assert!(
        (bass + 6.0).abs() <= 1.0,
        "the bass is {bass} dB where -6 was asked"
    );
    assert!(
        chord.abs() <= 0.2,
        "the chord moved {chord} dB with the bass"
    );
}

#[test]
fn hear_plays_a_bus_as_found_as_sent_or_everything_but_it() {
    let m = made();
    let rest = sum(&[&m.chord, &m.bass]);
    let play = |hear: usize| {
        let mut runner = with(&[(HEAR, hear as f64)]);
        heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent])
    };
    // As sent: the bus itself, in time with everything else.
    let (out, late) = play(HEAR_SENT);
    let off = less(&out, &later(&m.hits_sent, late));
    let worst = off[LEARNT..]
        .iter()
        .fold(0.0f32, |most, x| most.max(x.abs()));
    assert!(worst < 1e-5, "as sent it is {worst} off the bus");
    // As found: the hits as the chain left them, and little else.
    // What is not them is 13 dB under them.
    let (out, late) = play(HEAR_FOUND);
    let off = less(&out, &later(&m.hits, late));
    let missed = rms_db(&off[LEARNT..]) - rms_db(&m.hits[LEARNT..]);
    assert!(
        missed <= -10.0,
        "as found it is {missed} dB off the hits in the mix"
    );
    // The rest: the mix with the hits gone from it, to 13 dB under
    // where they were.
    let (out, late) = play(HEAR_REST);
    let off = less(&out, &later(&rest, late));
    let left = rms_db(&off[LEARNT..]) - rms_db(&m.hits[LEARNT..]);
    assert!(left <= -10.0, "{left} dB of the hits is left in the rest");
}

#[test]
fn a_side_input_with_nothing_on_it_changes_nothing_and_a_bus_not_in_the_mix_next_to_nothing() {
    let m = made();
    let up = [
        (BACK, 150.0),
        (EDGE, 12.0),
        (LEVEL, 6.0),
        (SECOND + BACK, 150.0),
        (SECOND + EDGE, 12.0),
        (SECOND + LEVEL, 6.0),
    ];
    let silent = vec![0.0f32; LONG];
    let mut runner = with(&up);
    let (out, late) = heard(&mut runner, &m.mix, [&silent, &silent]);
    let off = less(&out, &later(&m.mix, late));
    let worst = off.iter().fold(0.0f32, |most, x| most.max(x.abs()));
    assert!(
        worst < 1e-5,
        "with nothing routed it is {worst} off the mix"
    );
    // The same hits a third of a beat on are in the first side input
    // and not in the mix; the bass is in both. 40 dB under the mix
    // is what is moved. With the bass not sent, the hits are taken
    // for some of it, a kick being a low note itself: then a tenth
    // of them is found there (`NOVELTY.md`, where it is under).
    let other = later(&m.hits_sent, (0.2 * RATE) as usize);
    let mut runner = with(&[(BACK, 100.0), (EDGE, 6.0), (LEVEL, 3.0)]);
    let rest = sum(&[&m.chord, &m.bass]);
    let (out, late) = heard(&mut runner, &rest, [&other, &m.bass_sent]);
    let was = later(&rest, late);
    let off = rms_db(&less(&out, &was)[LEARNT..]) - rms_db(&was[LEARNT..]);
    assert!(
        off <= -20.0,
        "a bus that is not in the mix moved it: {off} dB"
    );
}

#[test]
fn a_bus_on_one_side_is_given_back_on_that_side_only() {
    let m = made();
    let silent = vec![0.0f32; LONG];
    let rest = sum(&[&m.chord, &m.bass]);
    let input = vec![
        m.mix.clone(),
        rest.clone(),
        m.hits_sent.clone(),
        silent.clone(),
        silent.clone(),
        silent,
    ];
    let mut runner = with(&[(BACK, 100.0), (EDGE, 6.0)]);
    let out = runner.render(&input, LONG, 256);
    let late = runner.latency() as usize;
    let right = less(&out[1], &later(&rest, late));
    let worst = right.iter().fold(0.0f32, |most, x| most.max(x.abs()));
    assert!(
        worst < 1e-5,
        "the side with no hits is {worst} off what it was"
    );
    let left = less(&out[0], &later(&m.mix, late));
    assert!(
        rms_db(&left[LEARNT..]) > -60.0,
        "the side with the hits was not touched"
    );
}

#[test]
fn with_match_on_what_goes_out_is_as_loud_as_what_came_in() {
    let m = made();
    let loud = [(BACK, 150.0), (LEVEL, 6.0), (SECOND + LEVEL, 6.0)];
    let level = |matched: f64| {
        let mut settings = loud.to_vec();
        settings.push((MATCH, matched));
        let mut runner = with(&settings);
        let (out, late) = heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
        rms_db(&out[LEARNT + late..]) - rms_db(&m.mix[LEARNT..])
    };
    let (free, held) = (level(0.0), level(1.0));
    assert!(
        free >= 3.0,
        "unmatched it is only {free} dB louder: not enough to test"
    );
    assert!(
        held.abs() <= 0.5,
        "matched it is {held} dB off what came in"
    );
}

#[test]
fn the_meters_say_what_each_bus_reads_as_and_what_the_chain_takes_off_the_hits() {
    let m = made();
    let mut runner = with(&[]);
    heard(&mut runner, &m.mix, [&m.hits_sent, &m.bass_sent]);
    let meters = runner.meters().to_vec();
    let of = |key: usize, meter: usize| meters[meter + key * METERS_PER_KEY];
    // The hits read as strikes and the bass as something held: 0.84
    // of the hits is their strikes, and none of the bass.
    assert!(
        of(0, READS) >= READS_AS_STRIKES,
        "the hits read {} as strikes",
        of(0, READS)
    );
    assert!(
        of(1, READS) < READS_AS_STRIKES,
        "the bass reads {} as strikes",
        of(1, READS)
    );
    // Both are in the mix and in time.
    for key in 0..2 {
        assert!(
            of(key, THERE) > 0.5,
            "key {key} is in the mix: {}",
            of(key, THERE)
        );
        assert_eq!(lag_read(of(key, LAG)), 0);
    }
    // What the chain takes off the first 20 ms of the kicks and
    // snares against what it takes between them, and what the first
    // key's meter says of it.
    let starts: Vec<usize> = m.kicks.iter().chain(&m.snares).copied().collect();
    let on: f64 = starts.iter().map(|at| taken(&m, *at)).sum::<f64>() / starts.len() as f64;
    let told = more_read(of(0, MORE));
    assert!(
        told >= 0.5 * on && told <= 1.3 * on,
        "the chain takes {on} dB more off the hits and the meter says {told} dB"
    );
    // And the bass dips as far under the first key's hits.
    let under = more_read(of(1, MORE));
    assert!(
        under >= 0.5 * on && under <= 1.3 * on,
        "the bass dips {on} dB under the hits and the meter says {under} dB"
    );
}

#[test]
fn a_bus_that_arrives_early_is_said_to_be_and_is_still_found() {
    let m = made();
    let early: Vec<f32> = (0..LONG)
        .map(|i| m.hits_sent.get(i + 37).copied().unwrap_or(0.0))
        .collect();
    let mut runner = with(&[(HEAR, HEAR_FOUND as f64)]);
    let (out, late) = heard(&mut runner, &m.mix, [&early, &m.bass_sent]);
    assert_eq!(lag_read(runner.meters()[LAG]), 37);
    let off = less(&out, &later(&m.hits, late));
    let from = 4 * RATE as usize;
    let missed = rms_db(&off[from..]) - rms_db(&m.hits[from..]);
    assert!(
        missed <= -10.0,
        "found early, it is {missed} dB off the hits in the mix"
    );
}

// The page reads two meters by these sums (`ui/seen.js`, held to the
// same numbers in `ui/test.js`): change one and change the other.
#[test]
fn the_lag_and_the_squeeze_are_told_to_the_page_as_it_reads_them() {
    for (lag, told) in [
        (0isize, 0.5),
        (37, 0.5 + 37.0 / 2048.0),
        (-11, 0.5 - 11.0 / 2048.0),
    ] {
        assert!((lag_told(lag) - told).abs() < 1e-12);
        assert_eq!(lag_read(told), lag);
    }
    for (db, told) in [
        (0.0, 0.5),
        (2.6, 0.5 + 2.6 / 48.0),
        (-3.0, 0.5 - 3.0 / 48.0),
    ] {
        assert!((more_told(db) - told).abs() < 1e-12);
        assert!((more_read(told) - db).abs() < 1e-9);
    }
}

// A bus that is the whole mix, turned 12 dB down: what comes out is
// the mix 12 dB down, which it can only be if what was found and
// taken off lines up with the mix to the sample. At 96 kHz the
// finding is done at half the rate, so this is what holds the two
// together.
#[test]
fn at_twice_the_rate_what_is_found_still_lines_up_with_the_mix() {
    let mut worst = Vec::new();
    for rate in [48_000.0f32, 96_000.0] {
        let n = 4 * rate as usize;
        let mut seed = 0x9E37_79B9u32;
        let mut filters = [Svf::new(rate); 4];
        filters.iter_mut().for_each(|f| f.set(6000.0, 0.707));
        // Noise under 6 kHz, in bursts, so there is something to find
        // it by. Next to nothing of it is over 20 kHz, which at 96
        // kHz is not looked for.
        let mix: Vec<f32> = (0..n)
            .map(|i| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let since = (i % (rate as usize / 4)) as f32 / rate;
                let loud = 0.05 + 0.4 * (-since / 0.05).exp();
                let x = loud * (seed as f32 / u32::MAX as f32 * 2.0 - 1.0);
                filters.iter_mut().fold(x, |x, f| f.next(x).low)
            })
            .collect();
        let silent = vec![0.0f32; n];
        let mut runner = Runner::<Hindsight>::new(rate, 256);
        runner.params[LEVEL] = Hindsight::PARAMS[LEVEL].normalized(-12.0);
        let input: Vec<Vec<f32>> = [&mix, &mix, &mix, &mix, &silent, &silent]
            .iter()
            .map(|x| x.to_vec())
            .collect();
        let out = runner.render(&input, n, 256).remove(0);
        let late = runner.latency() as usize;
        let from = 2 * rate as usize;
        let was = &later(&mix, late)[from..];
        let level = 20.0 * share(&out[from..], was).log10();
        // And what is left once the mix 12 dB down is taken from it:
        // a sample out of line would leave the top of the noise.
        let wanted: Vec<f32> = was.iter().map(|x| 0.2512 * x).collect();
        let left = rms_db(&less(&out[from..], &wanted)) - rms_db(&wanted);
        worst.push((level, left));
    }
    // 65 dB under it at both rates.
    let ((level, left), (level_twice, left_twice)) = (worst[0], worst[1]);
    assert!(
        (level + 12.0).abs() <= 0.5 && left <= -40.0,
        "at 48 kHz the mix as a bus, 12 dB down, is {level} dB, with {left} dB beside it"
    );
    assert!(
        (level_twice + 12.0).abs() <= 0.5 && left_twice <= -40.0,
        "at 96 kHz it is {level_twice} dB with {left_twice} dB beside it"
    );
}

// What Back does to a recording, where one is to hand: `PLAYED` names
// a folder of raw mono floats at 48 kHz, `drums.f32` and `rest.f32`
// as they sit in a mix after its chain (they sum to the mix),
// `key.f32` the drums as they were sent and `key_bass.f32` the bass
// as it was. None is kept here.
// `PLAYED=/dir cargo test --release -p hindsight what_back_does -- --ignored --nocapture`
#[test]
#[ignore]
fn what_back_does_to_played_sound() {
    let Ok(dir) = std::env::var("PLAYED") else {
        println!("no played sound: set PLAYED");
        return;
    };
    let load = |name: &str| -> Vec<f32> {
        std::fs::read(format!("{dir}/{name}.f32"))
            .unwrap_or_default()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect()
    };
    let (drums, rest, key, key_bass) = (load("drums"), load("rest"), load("key"), load("key_bass"));
    let n = drums
        .len()
        .min(rest.len())
        .min(key.len())
        .min(key_bass.len());
    let mix: Vec<f32> = (0..n).map(|i| drums[i] + rest[i]).collect();
    // Where the drums as sent strike: 5 ms of them 9 dB over the 20
    // ms before, and within 20 dB of their loudest.
    let power = |x: &[f32], from: usize, long: usize| energy(&x[from..from + long]) / long as f64;
    let top = (0..n - 240)
        .step_by(240)
        .map(|i| power(&key, i, 240))
        .fold(0.0, f64::max);
    let mut starts = Vec::new();
    let mut i = 2 * RATE as usize;
    while i + 4800 < n {
        if power(&key, i, 240) > 8.0 * power(&key, i - 960, 960) && power(&key, i, 240) > 0.01 * top
        {
            starts.push(i);
            i += 4800;
        } else {
            i += 48;
        }
    }
    println!("{} s, {} hits", n / RATE as usize, starts.len());
    for (name, settings) in [
        ("as it is", vec![]),
        ("Back 100 on the drums", vec![(BACK, 100.0)]),
        (
            "Back 100 on both",
            vec![(BACK, 100.0), (SECOND + BACK, 100.0)],
        ),
        ("Edge 6 dB over 4 kHz", vec![(EDGE, 6.0)]),
    ] {
        let mut runner = with(&settings);
        let (out, late) = heard(&mut runner, &mix[..n], [&key[..n], &key_bass[..n]]);
        let drums_out = less(&out, &later(&rest[..n], late));
        // How loud the drums sit against the drums as sent, in the
        // 20 ms from each hit and in the 20 ms a tenth of a second
        // before it.
        let (mut on, mut off, mut count) = (0.0, 0.0, 0.0);
        for at in &starts {
            let before = at - 4800;
            if power(&key, before, 960) < 1e-4 * top {
                continue;
            }
            on += db(power(&drums_out, at + late, 960) / power(&key, *at, 960));
            off += db(power(&drums_out, before + late, 960) / power(&key, before, 960));
            count += 1.0;
        }
        let peak = |x: &[f32]| 20.0 * (x.iter().fold(0.0f32, |m, s| m.max(s.abs())) as f64).log10();
        let meters = runner.meters();
        println!(
            "{name}: hits sit {:.1} dB against as sent, between them {:.1} ({count} hits); peak {:.2} dB against {:.2}; the meters say {:.1} and {:.1} dB, read {:.2} and {:.2}",
            on / count,
            off / count,
            peak(&out),
            peak(&mix),
            more_read(meters[MORE]),
            more_read(meters[MORE + METERS_PER_KEY]),
            meters[READS],
            meters[READS + METERS_PER_KEY],
        );
    }
}

// What a tone's sine and cosine sum to over a stretch.
fn phasor(x: &[f32], hz: f32, rate: f32) -> (f64, f64) {
    x.iter().enumerate().fold((0.0, 0.0), |(c, s), (i, v)| {
        let w = 2.0 * std::f64::consts::PI * hz as f64 * i as f64 / rate as f64;
        (c + *v as f64 * w.cos(), s + *v as f64 * w.sin())
    })
}

// A bus that is the whole mix, turned 12 dB down, with tones at the
// top of hearing in it, at `rate`, playing or rendering and with When
// playing at `played`: for each tone how far it is from where it should
// be and what is beside it, in dB.
fn top_of_hearing(rate: f32, rendering: bool, played: f64) -> Vec<(f32, f64, f64)> {
    let tones = [16_000.0f32, 19_000.0, 19_500.0, 20_000.0];
    let n = 4 * rate as usize;
    let mut seed = 0x9E37_79B9u32;
    let mut filters = [Svf::new(rate); 4];
    filters.iter_mut().for_each(|f| f.set(6000.0, 0.707));
    let mix: Vec<f32> = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let since = (i % (rate as usize / 4)) as f32 / rate;
            let loud = 0.05 + 0.4 * (-since / 0.05).exp();
            let x = loud * (seed as f32 / u32::MAX as f32 * 2.0 - 1.0);
            let t = i as f32 / rate;
            let top: f32 = tones
                .iter()
                .map(|hz| 0.02 * (2.0 * std::f32::consts::PI * hz * t).sin())
                .sum();
            filters.iter_mut().fold(x, |x, f| f.next(x).low) + top
        })
        .collect();
    let silent = vec![0.0f32; n];
    let mut runner = Runner::<Hindsight>::new(rate, 256);
    runner.params[LEVEL] = Hindsight::PARAMS[LEVEL].normalized(-12.0);
    runner.params[PLAYED] = played;
    runner.set_rendering(rendering);
    runner.settle();
    let input: Vec<Vec<f32>> = [&mix, &mix, &mix, &mix, &silent, &silent]
        .iter()
        .map(|x| x.to_vec())
        .collect();
    let out = runner.render(&input, n, 256).remove(0);
    let late = runner.latency() as usize;
    let from = 2 * rate as usize;
    let wanted: Vec<f32> = later(&mix, late)[from..]
        .iter()
        .map(|x| 0.2512 * x)
        .collect();
    tones
        .iter()
        .map(|&hz| {
            let (o, w) = (phasor(&out[from..], hz, rate), phasor(&wanted, hz, rate));
            let power = |p: (f64, f64)| p.0 * p.0 + p.1 * p.1;
            let level = 10.0 * (power(o) / power(w)).log10();
            (hz, level, db(power((o.0 - w.0, o.1 - w.1)) / power(w)))
        })
        .collect()
}

// At 88.2 kHz the top of hearing is turned down with the rest and
// lines up with it, as at 48. It works at the full rate there: the
// filters that halve the rate would leave 20 kHz 1.9 dB too loud, as
// they did until 0.1.1.
#[test]
fn at_88_khz_the_top_of_hearing_is_turned_down_with_the_rest() {
    for (hz, level, off) in top_of_hearing(88_200.0, false, 0.0) {
        assert!(
            level.abs() <= 0.05 && off <= -50.0,
            "{hz} Hz is {level:+.2} dB from where it should be, with {off:.0} dB beside it"
        );
    }
}

// A render has no hurry: at 96 kHz it works at the full rate too, and
// what is beside the top of hearing is as far under as at 88.2, where
// playing at half the rate leaves it 40 dB under. Played As rendered it
// is the same.
#[test]
fn at_96_khz_it_works_at_the_full_rate_in_a_render_and_when_asked_to_playing() {
    for (name, rendering, played) in [("rendering", true, 0.0), ("played as rendered", false, 1.0)]
    {
        for (hz, level, off) in top_of_hearing(96_000.0, rendering, played) {
            assert!(
                level.abs() <= 0.05 && off <= -50.0,
                "{name}, {hz} Hz is {level:+.2} dB off, with {off:.0} dB beside it"
            );
        }
    }
}

// A render at As playing is what is heard, to the bit, at 96 kHz,
// where playing makes things cheaper and a render at Best does not.
#[test]
fn rendering_as_playing_is_what_is_heard_to_the_bit() {
    let rate = 96_000.0f32;
    let n = rate as usize;
    let mut seed = 0x2545_F491u32;
    let busy: Vec<f32> = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let t = i as f32 / rate;
            let beat = (t * 4.0).fract() / 4.0;
            let hit = (-beat * 60.0).exp() * (seed as f32 / u32::MAX as f32 - 0.5);
            let note = 0.2 * (std::f32::consts::TAU * 220.0 * t).sin();
            let top = 0.02 * (std::f32::consts::TAU * 30_000.0 * t).sin();
            hit + note + top
        })
        .collect();
    let out = |rendering: bool| {
        let mut runner = Runner::<Hindsight>::new(rate, 256);
        runner.params[RENDER] = Hindsight::PARAMS[RENDER].normalized(1.0);
        runner.set_rendering(rendering);
        runner.render(
            &[
                busy.clone(),
                busy.clone(),
                busy.clone(),
                busy.clone(),
                busy.clone(),
                busy.clone(),
            ],
            n,
            256,
        )
    };
    assert!(
        out(false) == out(true),
        "a render at As playing is not what is heard"
    );
}
