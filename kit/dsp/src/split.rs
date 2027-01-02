//! A mix by band with no latency (`docs/multiband.md`, "With no latency").
//!
//! A filter with no turn of phase has to hear ahead. One that does not
//! turns the phase round a border, and a mix is then right only if the dry
//! sound is turned the same. So each border here is a pair of Linkwitz and
//! Riley's filters, 24 dB an octave either way, which add up to an all-pass,
//! and the dry sound goes through that all-pass:
//!
//! ```text
//! out = A(dry) + sum of mix[b] * B[b](wet - dry),    sum of B[b] = A
//! ```
//!
//! Every band is in step with every other and with the dry sound, so at no
//! pitch does anything cancel, what is heard of the change is never more
//! than was set, and a sound the plugin did not change comes out as loud as
//! it went in at every pitch. What is given up is its phase, turned once
//! round at each border.
//!
//! With the bands alike there is nothing to tell apart and nothing is
//! turned: that is the plain mix, which is the caller's.

use crate::bands::{BandMix, LANES, MOST_BANDS};

const BORDERS: usize = MOST_BANDS - 1;
// The damping of the two halves of each filter.
const DAMP: f64 = std::f64::consts::SQRT_2;
// What a move of a border or a mix is eased over, and how long the fade is
// from one number of bands to another.
const EASE_MS: f64 = 20.0;
const FADE_MS: f64 = 20.0;
// How many turns of its border a filter is given to settle before it is
// heard: 60 dB.
const SETTLES: f64 = 1.6;

// One filter of two poles: what it gives under, round and over its pitch.
#[derive(Debug, Clone, Copy, Default)]
struct Svf {
    a: f64,
    b: f64,
}

// What a filter at one pitch is made of.
#[derive(Debug, Clone, Copy, Default)]
struct Coefs {
    a1: f64,
    a2: f64,
    a3: f64,
}

impl Coefs {
    fn new(g: f64) -> Self {
        let a1 = 1.0 / (1.0 + g * (g + DAMP));
        Self {
            a1,
            a2: g * a1,
            a3: g * g * a1,
        }
    }
}

impl Svf {
    // The band round the pitch, and what is under it.
    #[inline(always)]
    fn next(&mut self, c: &Coefs, x: f64) -> (f64, f64) {
        let past = x - self.b;
        let round = c.a1 * self.a + c.a2 * past;
        let under = self.b + c.a2 * self.a + c.a3 * past;
        self.a = 2.0 * round - self.a;
        self.b = 2.0 * under - self.b;
        (round, under)
    }
}

// One border's filters for one signal.
#[derive(Debug, Clone, Copy, Default)]
struct Edge {
    dry: Svf,
    // The change as it comes up to this border, and what of it is over.
    change: Svf,
    over: Svf,
    // What the bands below came to.
    under: [Svf; 2],
}

// One number of bands, with its filters.
#[derive(Debug, Clone)]
struct Way {
    // One is the plain mix, and filters nothing.
    count: usize,
    g: [f64; BORDERS],
    to_g: [f64; BORDERS],
    coefs: [Coefs; BORDERS],
    mix: [f64; MOST_BANDS],
    to_mix: [f64; MOST_BANDS],
    moves: bool,
    lanes: [[Edge; BORDERS]; LANES],
}

impl Way {
    fn plain() -> Self {
        Self {
            count: 1,
            g: [0.0; BORDERS],
            to_g: [0.0; BORDERS],
            coefs: [Coefs::default(); BORDERS],
            mix: [0.0; MOST_BANDS],
            to_mix: [0.0; MOST_BANDS],
            moves: false,
            lanes: [[Edge::default(); BORDERS]; LANES],
        }
    }

    fn aim(&mut self, to: &BandMix, rate: f64) {
        for (g, hz) in self.to_g.iter_mut().zip(&to.borders[..to.count - 1]) {
            *g = (std::f64::consts::PI * *hz as f64 / rate).tan();
        }
        self.to_mix = to.mixes.map(f64::from);
        self.moves = true;
    }

    // At once, from silence.
    fn start(&mut self, to: &BandMix, rate: f64) {
        self.count = to.count;
        self.aim(to, rate);
        self.g = self.to_g;
        self.coefs = self.g.map(Coefs::new);
        self.mix = self.to_mix;
        self.moves = false;
        self.silence();
    }

    fn silence(&mut self) {
        self.lanes = [[Edge::default(); BORDERS]; LANES];
    }

    // A frame nearer what was asked for.
    fn ease(&mut self, pole: f64) {
        let mut far = false;
        let mut near = |now: &mut f64, to: f64| {
            let next = to + (*now - to) * pole;
            let there = (next - to).abs() <= 1e-6 * to.abs() + 1e-9;
            *now = if there { to } else { next };
            far |= !there;
        };
        for k in 0..self.count - 1 {
            if self.g[k] != self.to_g[k] {
                near(&mut self.g[k], self.to_g[k]);
                self.coefs[k] = Coefs::new(self.g[k]);
            }
        }
        for (mix, to) in self.mix.iter_mut().zip(self.to_mix) {
            near(mix, to);
        }
        self.moves = far;
    }

    // Built up from the lowest band: at each border what the bands below
    // came to is kept under it, and the band above is added over it.
    #[inline]
    fn next(&mut self, lane: usize, dry: f64, change: f64) -> f64 {
        let (mut dry, mut change) = (dry, change);
        let mut sum = self.mix[0] * change;
        let edges = self.lanes[lane].iter_mut().zip(&self.coefs);
        for (k, (edge, c)) in edges.take(self.count - 1).enumerate() {
            let (round, _) = edge.dry.next(c, dry);
            dry -= 2.0 * DAMP * round;
            let (round, under) = edge.change.next(c, change);
            let high = change - DAMP * round - under;
            change -= 2.0 * DAMP * round;
            let (round, under) = edge.over.next(c, high);
            let high = high - DAMP * round - under;
            let (_, low) = edge.under[0].next(c, sum);
            let (_, low) = edge.under[1].next(c, low);
            sum = low + self.mix[k + 1] * high;
        }
        dry + sum
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cross {
    Rest,
    // The other way's filters are filling, for this many frames more.
    Fill(usize),
    Fade(f64),
}

/// The mix by band with no latency. Allocates nothing.
#[derive(Debug, Clone)]
pub(crate) struct Split {
    rate: f64,
    ways: [Way; 2],
    cur: usize,
    cross: Cross,
    pole: f64,
    fade_by: f64,
}

// What is to be filtered: one band where they are all alike.
fn needed(to: &BandMix) -> usize {
    if to.flat().is_some() { 1 } else { to.count }
}

impl Split {
    pub fn new(rate: f32) -> Self {
        let rate = rate as f64;
        Self {
            rate,
            ways: [Way::plain(), Way::plain()],
            cur: 0,
            cross: Cross::Rest,
            pole: (-1.0 / (EASE_MS * 0.001 * rate)).exp(),
            fade_by: 1.0 / (FADE_MS * 0.001 * rate),
        }
    }

    /// Whether it is the plain mix and nothing else, which is the caller's
    /// to work out.
    #[inline]
    pub fn is_plain(&self) -> bool {
        self.cross == Cross::Rest && self.ways[self.cur].count == 1
    }

    /// Set at once, for before the sound. `to` is kept in its bounds.
    pub fn start(&mut self, to: &BandMix) {
        self.cross = Cross::Rest;
        self.set(self.cur, to);
    }

    fn set(&mut self, way: usize, to: &BandMix) {
        match needed(to) {
            1 => self.ways[way].count = 1,
            _ => self.ways[way].start(to, self.rate),
        }
    }

    /// Forgets the sound, and has what was being crossed to.
    pub fn reset(&mut self) {
        if self.cross != Cross::Rest {
            self.cur ^= 1;
            self.cross = Cross::Rest;
        }
        self.ways.iter_mut().for_each(Way::silence);
    }

    /// Moves to `to`. Not while it is crossing, when it says so and is to
    /// be asked again.
    pub fn tend(&mut self, to: &BandMix) -> bool {
        if self.cross != Cross::Rest {
            return false;
        }
        let count = needed(to);
        if count == self.ways[self.cur].count {
            if count > 1 {
                self.ways[self.cur].aim(to, self.rate);
            }
            return true;
        }
        self.set(self.cur ^ 1, to);
        let fill = match count {
            1 => 0,
            _ => (SETTLES / to.borders[0] as f64 * self.rate) as usize,
        };
        self.cross = Cross::Fill(fill);
        true
    }

    /// A frame on. Once a frame, before its signals.
    #[inline]
    pub fn step(&mut self) {
        for way in &mut self.ways {
            if way.count > 1 && way.moves {
                way.ease(self.pole);
            }
        }
        self.cross = match self.cross {
            Cross::Rest => Cross::Rest,
            Cross::Fill(0) => Cross::Fade(0.0),
            Cross::Fill(n) => Cross::Fill(n - 1),
            Cross::Fade(t) if t + self.fade_by >= 1.0 => {
                self.cur ^= 1;
                Cross::Rest
            }
            Cross::Fade(t) => Cross::Fade(t + self.fade_by),
        };
    }

    /// One signal of the frame: the dry sound, what was changed of it, and
    /// the plain mix of the two.
    #[inline]
    pub fn next(&mut self, lane: usize, dry: f32, change: f32, plain: f32) -> f32 {
        let (cur, other) = (self.cur, self.cur ^ 1);
        let mut of = |way: usize| match self.ways[way].count {
            1 => plain as f64,
            _ => self.ways[way].next(lane, dry as f64, change as f64),
        };
        let now = of(cur);
        match self.cross {
            Cross::Rest => now as f32,
            Cross::Fill(_) => {
                of(other);
                now as f32
            }
            Cross::Fade(t) => (now + (of(other) - now) * t) as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BandMix, Bands};
    use std::f64::consts::TAU;

    const RATE: f32 = 48_000.0;

    fn mix_of(borders: &[f32], mixes: &[f32]) -> BandMix {
        let mut mix = BandMix::plain(0.0);
        mix.count = mixes.len();
        mix.borders[..borders.len()].copy_from_slice(borders);
        mix.mixes[..mixes.len()].copy_from_slice(mixes);
        mix.at_once = true;
        mix
    }

    fn made(mix: BandMix) -> Bands {
        let mut bands = Bands::new(RATE, mix.latency_ms());
        bands.start(mix);
        assert_eq!(bands.delay(), 0);
        bands
    }

    // What comes out for an impulse in the dry sound and in the wet, as a
    // gain at `hz`, with its phase.
    fn gains(mix: BandMix, hz: f32) -> [(f64, f64); 2] {
        [(1.0, 0.0), (0.0, 1.0)].map(|(dry, wet)| {
            let mut bands = made(mix);
            (0..24_000).fold((0.0, 0.0), |(re, im), i| {
                let on = if i == 0 { 1.0 } else { 0.0 };
                let out = bands.next(0, dry * on, wet * on) as f64;
                let (sin, cos) = (TAU * hz as f64 * i as f64 / RATE as f64).sin_cos();
                (re + out * cos, im - out * sin)
            })
        })
    }

    fn size((re, im): (f64, f64)) -> f64 {
        re.hypot(im)
    }

    const PITCHES: [f32; 12] = [
        30.0, 80.0, 120.0, 160.0, 400.0, 790.0, 1000.0, 2500.0, 4900.0, 5300.0, 9000.0, 16_000.0,
    ];

    fn cases() -> [BandMix; 4] {
        [
            mix_of(&[800.0], &[1.0, 0.0]),
            mix_of(&[800.0], &[0.5, 0.0]),
            mix_of(&[120.0, 800.0, 5000.0], &[1.0, 0.0, 1.0, 0.0]),
            mix_of(
                &[60.0, 110.0, 800.0, 850.0, 12_000.0],
                &[0.0, 1.0, 0.2, 0.9, 0.0, 1.0],
            ),
        ]
    }

    #[test]
    fn with_no_latency_what_was_not_changed_is_as_loud_as_it_came_at_every_pitch() {
        for mix in cases() {
            for hz in PITCHES {
                let [(a, b), (c, d)] = gains(mix, hz);
                let both = size((a + c, b + d));
                assert!((both - 1.0).abs() < 1e-4, "{mix:?}, {hz} Hz: {both}");
            }
        }
    }

    #[test]
    fn with_no_latency_dry_and_wet_are_in_step_and_share_the_sound_between_them() {
        for mix in cases() {
            for hz in PITCHES {
                let [dry, wet] = gains(mix, hz);
                let shared = size(dry) + size(wet);
                assert!((shared - 1.0).abs() < 1e-4, "{mix:?}, {hz} Hz: {shared}");
            }
        }
    }

    #[test]
    fn with_no_latency_each_band_has_its_mix_in_its_middle() {
        let mixes = [1.0, 0.0, 0.6, 0.0];
        let mix = mix_of(&[120.0, 1200.0, 9000.0], &mixes);
        for (hz, want) in [30.0, 380.0, 3300.0, 20_000.0].into_iter().zip(mixes) {
            let [_, wet] = gains(mix, hz).map(size);
            assert!(
                (wet - want as f64).abs() < 0.02,
                "{hz} Hz: {wet}, for {want}"
            );
        }
        // 24 dB an octave: two octaves over the last border, 48 dB down.
        let low = mix_of(&[500.0], &[1.0, 0.0]);
        let down = 20.0 * size(gains(low, 2000.0)[1]).log10();
        assert!((down + 48.0).abs() < 1.0, "{down} dB");
    }

    #[test]
    fn with_no_latency_bands_alike_are_the_plain_mix_to_the_bit() {
        for at in [0.0, 0.37, 1.0] {
            let mut bands = made(mix_of(&[120.0, 800.0], &[at; 3]));
            let mut plain = made(BandMix::plain(at));
            for i in 0..4000 {
                let dry = (i as f32 * 0.04).sin() * 0.7;
                let wet = (dry * 3.0).tanh();
                assert_eq!(bands.next(0, dry, wet), plain.next(0, dry, wet));
            }
        }
    }

    #[test]
    fn with_no_latency_nothing_asked_for_while_it_plays_is_a_jump() {
        let steps = [
            BandMix::plain(1.0),
            mix_of(&[300.0], &[1.0, 0.0]),
            mix_of(&[3000.0], &[0.0, 1.0]),
            mix_of(&[200.0, 3000.0], &[0.0, 1.0, 0.3]),
            mix_of(&[200.0, 3000.0], &[0.4, 0.4, 0.4]),
            BandMix::plain(0.0),
        ];
        let mut bands = made(steps[0]);
        let (mut last, mut i) = (0.0f32, 0);
        for to in steps {
            for _ in 0..200 {
                bands.tend(to);
                for _ in 0..64 {
                    let x = (std::f32::consts::TAU * 400.0 * i as f32 / RATE).sin();
                    let out = bands.next(0, 0.0, x);
                    bands.next(1, 0.0, x);
                    // At full scale it moves 0.0524 a sample by itself.
                    assert!((out - last).abs() < 0.06, "{to:?}: {last} to {out}");
                    (last, i) = (out, i + 1);
                }
            }
            // And it is where it would have begun.
            let mut fresh = made(to);
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for k in 0..9600 {
                let x = (std::f32::consts::TAU * 400.0 * (i + k) as f32 / RATE).sin();
                let (now, new) = (bands.next(0, 0.0, x), fresh.next(0, 0.0, x));
                bands.next(1, 0.0, x);
                fresh.next(1, 0.0, x);
                last = now;
                if k > 4800 {
                    (a, b) = (a.max(now.abs()), b.max(new.abs()));
                }
            }
            i += 9600;
            assert!((a - b).abs() < 1e-3, "{to:?}: {a}, begun afresh {b}");
        }
    }

    #[test]
    fn with_no_latency_the_two_signals_are_turned_alike_and_kept_apart() {
        let mut bands = made(cases()[3]);
        let mut alone = made(cases()[3]);
        for i in 0..4000 {
            let (x, y) = ((i as f32 * 0.05).sin(), (i as f32 * 0.31).sin());
            let one = bands.next(0, x, y);
            let other = bands.next(1, y, x);
            assert_eq!(one, alone.next(0, x, y));
            alone.next(1, 0.0, 0.0);
            let _ = other;
        }
        let mut same = made(cases()[2]);
        for i in 0..4000 {
            let x = (i as f32 * 0.05).sin();
            assert_eq!(same.next(0, x, 0.2), same.next(1, x, 0.2));
        }
    }

    #[test]
    fn with_no_latency_it_forgets_the_sound_when_told() {
        let mut bands = made(cases()[2]);
        (0..4000).for_each(|i| {
            bands.next(0, (i as f32 * 0.05).sin(), 0.0);
            bands.next(1, 0.3, 0.0);
        });
        bands.reset();
        assert_eq!(bands.next(0, 0.0, 0.0), 0.0);
        assert_eq!(bands.next(1, 0.0, 0.0), 0.0);
    }

    #[test]
    fn with_no_latency_bands_of_any_width_need_none() {
        for mix in cases() {
            assert_eq!(mix.latency_ms(), 0);
            let linear = BandMix {
                at_once: false,
                ..mix
            };
            assert!(linear.latency_ms() > 0);
        }
    }

    #[test]
    #[ignore]
    fn cost() {
        for rate in [48_000.0f32, 96_000.0, 192_000.0] {
            for (what, mix) in ["one border", "one", "three", "five"].iter().zip(cases()) {
                let mut bands = Bands::new(rate, 0);
                bands.start(mix);
                let n = rate as usize * 2;
                let best = (0..3).fold(f64::MAX, |best, _| {
                    let began = std::time::Instant::now();
                    let mut sum = 0.0;
                    for i in 0..n {
                        let x = (i & 255) as f32 * 0.003;
                        sum += bands.next(0, x, x * 0.5) + bands.next(1, x, x * 0.4);
                    }
                    std::hint::black_box(sum);
                    best.min(began.elapsed().as_secs_f64() / 2.0)
                });
                println!("{rate} {what}: {:.3}% of a core", best * 100.0);
            }
        }
    }
}
