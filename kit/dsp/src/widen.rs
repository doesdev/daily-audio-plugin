//! The ways the middle is made into sides, to choose from: smeared in
//! time (`Smear`), parted by pitch, as one echo, a quarter turn behind
//! (`Turned`), or as the walls of a room (`Walls`). All but the walls
//! are all-passes, so every pitch is on the sides as loud as it is in
//! the middle, and each goes on the sides alone, opposite on the two,
//! so it is gone in mono.

use crate::smear::{EASE_MS, SPREAD_MOST_MS, Smear};
use crate::turned::Turned;
use crate::walls::Walls;

/// The ways by number: the first three in the order `kit::sides_by`
/// lists them, the rest in that of `kit::sides_further`.
pub const BY_SMEAR: usize = 0;
pub const BY_PITCH: usize = 1;
pub const BY_ECHO: usize = 2;
pub const BY_TURN: usize = 3;
pub const BY_ROOM: usize = 4;

/// Which way the two lists pick between them: the further one's, where
/// it picks one there is.
pub const fn widen_by(sides_by: usize, further: usize) -> usize {
    match further {
        1 => BY_TURN,
        2 => BY_ROOM,
        _ => sides_by,
    }
}

/// The shortest Spread, in ms, and what the shortest and the longest
/// come to by pitch: how many times in an octave the sound goes from
/// one side to the other and back.
const SPREAD_LEAST_MS: f64 = 2.0;
const TURNS: (f64, f64) = (1.0, 3.0);
/// How many all-passes turn it, enough to reach under the lowest note
/// there is at the most turns, and where the highest of them stands.
const SECTIONS: usize = 32;
const HIGHEST_HZ: f64 = 18_000.0;
// How often the all-passes are worked out again while Spread moves, in
// samples, and how fast it is followed, in ms: slower than an echo's,
// as every low pitch is turned many times on the way.
const EVERY: u32 = 8;
const FAN_EASE_MS: f64 = 150.0;

/// The sound parted by pitch: a row of short all-passes evenly spaced
/// in octaves, each of which turns what is above it once round against
/// what is below. Put on the sides, a pitch turned none of the way
/// round is on the left, one half way round on the right and one a
/// quarter of the way on both alike. Each rings for a few waves of its
/// own pitch and no longer, so the top of a hit is still together.
struct Fan {
    rate: f64,
    // Each all-pass as two turns of a pair of numbers (a normalised
    // lattice), and what it holds. A turn neither adds nor loses
    // anything, so one that is moved lets go of no more than it holds.
    turn: [[f64; 4]; SECTIONS],
    held: [[f64; 2]; SECTIONS],
    turns: Option<f64>,
    ease: f64,
    since: u32,
}

impl Fan {
    fn new(rate: f32) -> Self {
        Self {
            rate: rate as f64,
            turn: [[0.0; 4]; SECTIONS],
            held: [[0.0; 2]; SECTIONS],
            turns: None,
            ease: 1.0 - (-(EVERY as f64) / (FAN_EASE_MS * 0.001 * rate as f64)).exp(),
            since: 0,
        }
    }

    fn reset(&mut self) {
        self.held = [[0.0; 2]; SECTIONS];
    }

    // Turns in an octave for a Spread of so many samples, evenly by
    // how many times longer it is.
    fn turns_for(&self, spread: f64) -> f64 {
        let ms = spread / self.rate * 1_000.0;
        let most = SPREAD_MOST_MS as f64 / SPREAD_LEAST_MS;
        let along = ((ms / SPREAD_LEAST_MS).max(1.0).ln() / most.ln()).min(1.0);
        TURNS.0 * (TURNS.1 / TURNS.0).powf(along)
    }

    fn place(&mut self, turns: f64) {
        let top = HIGHEST_HZ.min(0.42 * self.rate);
        for (i, turn) in self.turn.iter_mut().enumerate() {
            let hz = top * 2f64.powf(-(i as f64) / turns);
            let (sin, cos) = (std::f64::consts::TAU * hz / self.rate).sin_cos();
            // As narrow as they stand close, which turns the sound
            // evenly from one to the next.
            let a = sin / (2.0 * turns);
            // The cosine of each, and the sine that goes with it.
            let k = (1.0 - a) / (1.0 + a);
            *turn = [-cos, sin, k, (1.0 - k * k).sqrt()];
        }
        self.turns = Some(turns);
    }

    #[inline]
    fn next(&mut self, x: f64, spread: f64) -> f64 {
        if self.since == 0 {
            let want = self.turns_for(spread);
            match self.turns {
                None => self.place(want),
                Some(now) if (want - now).abs() > 1e-4 => {
                    self.place(now + (want - now) * self.ease);
                }
                Some(_) => {}
            }
        }
        self.since = (self.since + 1) % EVERY;
        self.turn
            .iter()
            .zip(&mut self.held)
            .fold(x, |x, ([k1, c1, k2, c2], held)| {
                let v = c2 * x - k2 * held[1];
                let out = k2 * x + c2 * held[1];
                *held = [c1 * v - k1 * held[0], k1 * v + c1 * held[0]];
                out
            })
    }
}

/// The sound once more, Spread later. It rests on whole samples and
/// glides between them, as the smear's stages do.
struct Echo {
    line: Vec<f64>,
    at: usize,
    length: Option<f64>,
    ease: f64,
}

impl Echo {
    fn new(rate: f32) -> Self {
        Self {
            line: vec![0.0; (SPREAD_MOST_MS * 0.001 * rate) as usize + 4],
            at: 0,
            length: None,
            ease: 1.0 - (-1.0 / (EASE_MS as f64 * 0.001 * rate as f64)).exp(),
        }
    }

    #[inline]
    fn next(&mut self, x: f64, spread: f64) -> f64 {
        let n = self.line.len();
        let want = spread.round().clamp(1.0, (n - 2) as f64);
        let mut now = self.length.unwrap_or(want);
        now += (want - now) * self.ease;
        if (want - now).abs() < 1e-3 {
            now = want;
        }
        self.length = Some(now);
        self.line[self.at] = x;
        let whole = now as usize;
        let part = now - whole as f64;
        let a = self.line[(self.at + n - whole) % n];
        let out = match part > 0.0 {
            true => a + (self.line[(self.at + n - whole - 1) % n] - a) * part,
            false => a,
        };
        self.at = (self.at + 1) % n;
        out
    }
}

/// The middle made into sides by whichever way is picked. Only that
/// one is worked out, and for a moment after another is picked the two
/// of them, one fading into the other.
pub struct Widen {
    smear: Smear,
    fan: Fan,
    echo: Echo,
    turned: Turned,
    walls: Walls,
    // The way heard, the one it is leaving, and how far it has come.
    way: Option<usize>,
    from: usize,
    come: f64,
    step: f64,
}

impl Widen {
    /// Room for the longest Spread at `rate`. Allocates.
    pub fn new(rate: f32) -> Self {
        Self {
            smear: Smear::new(rate),
            fan: Fan::new(rate),
            echo: Echo::new(rate),
            turned: Turned::new(rate),
            walls: Walls::new(rate),
            way: None,
            from: BY_SMEAR,
            come: 1.0,
            step: 1.0 / (EASE_MS as f64 * 0.001 * rate as f64),
        }
    }

    pub fn reset(&mut self) {
        self.smear.reset();
        self.fan.reset();
        self.echo.line.fill(0.0);
        self.turned.reset();
        self.walls.reset();
        self.come = 1.0;
    }

    /// One sample of the middle made into sides by `way`, `spread`
    /// samples long.
    #[inline]
    pub fn next(&mut self, x: f64, spread: f64, way: usize) -> f64 {
        let now = *self.way.get_or_insert(way);
        // One fade is seen through before another begins.
        if way != now && self.come >= 1.0 {
            self.begin(way);
            (self.from, self.way, self.come) = (now, Some(way), 0.0);
        }
        let now = self.way.unwrap_or(way);
        let made = self.by(now, x, spread);
        if self.come >= 1.0 {
            return made;
        }
        self.come = (self.come + self.step).min(1.0);
        // The two are hardly alike, so it is their powers that add up.
        // It sets off and arrives level, so that it is not heard to.
        let along = self.come * self.come * (3.0 - 2.0 * self.come);
        let (up, down) = (along * std::f64::consts::FRAC_PI_2).sin_cos();
        self.by(self.from, x, spread) * down + made * up
    }

    /// The left and the right as the sides made are to be put on them,
    /// asked for after `next` and once for each: the sound itself, to the
    /// bit, but by Turn, which is a quarter turn between two and turns
    /// this one as well. It is as loud at every pitch as it was. What the
    /// plugin mixes the result with, and matches it to, is this.
    #[inline]
    pub fn sound(&mut self, sides: [f32; 2]) -> [f32; 2] {
        let (comes, goes) = (self.way == Some(BY_TURN), self.from == BY_TURN);
        let fades = self.come < 1.0;
        if !comes && !(goes && fades) {
            return sides;
        }
        let turned = self.turned.sound(sides.map(f64::from));
        if !fades {
            return turned.map(|x| x as f32);
        }
        let along = self.come * self.come * (3.0 - 2.0 * self.come);
        let share = if comes { along } else { 1.0 - along };
        std::array::from_fn(|ch| {
            let x = sides[ch] as f64;
            (x + (turned[ch] - x) * share) as f32
        })
    }

    // What a way was left holding is from another moment: it starts
    // empty, and at the Spread asked for.
    fn begin(&mut self, way: usize) {
        match way {
            BY_PITCH => {
                self.fan.reset();
                self.fan.turns = None;
                self.fan.since = 0;
            }
            BY_ECHO => {
                self.echo.line.fill(0.0);
                self.echo.length = None;
            }
            BY_TURN => self.turned.reset(),
            BY_ROOM => self.walls.reset(),
            _ => self.smear.begin(),
        }
    }

    #[inline]
    fn by(&mut self, way: usize, x: f64, spread: f64) -> f64 {
        match way {
            BY_PITCH => self.fan.next(x, spread),
            BY_ECHO => self.echo.next(x, spread),
            BY_TURN => self.turned.quarter(x),
            BY_ROOM => self.walls.next(x, spread),
            _ => self.smear.next(x, spread),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_1_SQRT_2, TAU};

    const RATE: f32 = 48_000.0;
    const WAYS: [(&str, usize); 5] = [
        ("smear", BY_SMEAR),
        ("pitch", BY_PITCH),
        ("echo", BY_ECHO),
        ("turn", BY_TURN),
        ("room", BY_ROOM),
    ];
    // Those that are all-passes. A room is not one.
    const EVEN: std::ops::Range<usize> = 0..4;

    fn ms(spread: f64) -> f64 {
        spread * 0.001 * RATE as f64
    }

    fn rms(x: &[f64]) -> f64 {
        (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt()
    }

    fn db(x: f64) -> f64 {
        20.0 * x.max(1e-30).log10()
    }

    fn tone(hz: f64, n: usize) -> Vec<f64> {
        (0..n)
            .map(|i| (TAU * hz * i as f64 / RATE as f64).sin())
            .collect()
    }

    fn noise(n: usize) -> Vec<f64> {
        let mut seed = 1u32;
        (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                seed as f64 / u32::MAX as f64 - 0.5
            })
            .collect()
    }

    fn through(way: usize, spread: f64, x: &[f64]) -> Vec<f64> {
        let mut widen = Widen::new(RATE);
        x.iter().map(|x| widen.next(*x, ms(spread), way)).collect()
    }

    // The middle as it is to be heard with what is made of it, and that.
    fn both(way: usize, spread: f64, x: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let mut widen = Widen::new(RATE);
        x.iter()
            .map(|x| {
                let made = widen.next(*x, ms(spread), way);
                (widen.sound([*x as f32; 2])[0] as f64, made)
            })
            .unzip()
    }

    // Only what is over a kilohertz, twice through a plain high pass.
    fn top(x: &[f64]) -> Vec<f64> {
        let k = 1.0 - (-TAU * 1_000.0 / RATE as f64).exp();
        let once = |x: &[f64]| {
            let mut low = 0.0;
            x.iter()
                .map(|x| {
                    low += (x - low) * k;
                    x - low
                })
                .collect::<Vec<f64>>()
        };
        once(&once(x))
    }

    #[test]
    fn every_pitch_comes_out_as_loud_as_it_went_in_by_every_way() {
        for (name, way) in WAYS[EVEN].iter().copied() {
            for spread in [2.0, 9.0, 40.0] {
                for hz in [60.0, 440.0, 3_000.0, 15_000.0] {
                    let out = through(way, spread, &tone(hz, 72_000));
                    let off = db(rms(&out[48_000..]) / FRAC_1_SQRT_2);
                    assert!(off.abs() < 0.05, "{name}, {spread} ms, {hz} Hz: {off} dB");
                }
            }
        }
    }

    #[test]
    fn what_comes_out_is_heard_apart_from_what_went_in_by_every_way() {
        let x = noise(96_000);
        for (name, way) in WAYS {
            for spread in [2.0, 9.0, 40.0] {
                let (sound, out) = both(way, spread, &x);
                let (a, b) = (&sound[9_600..], &out[9_600..]);
                let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
                let alike = dot / (rms(a) * rms(b) * a.len() as f64);
                assert!(alike.abs() < 0.3, "{name}, {spread} ms: alike {alike}");
            }
        }
    }

    #[test]
    fn a_broad_sound_leans_to_neither_side() {
        // The middle and the sides made from it, as loud as it: what is
        // on the left against what is on the right, for noise as even
        // over the octaves as music is. An echo of 2 ms leaves every
        // note under 125 Hz on the left.
        let mut lows = [0.0f64; 5];
        let x: Vec<f64> = noise(192_000)
            .iter()
            .map(|x| {
                for (k, low) in lows.iter_mut().enumerate() {
                    let hz = 30.0 * 5f64.powi(k as i32);
                    let pole = (-TAU * hz / RATE as f64).exp();
                    *low = *low * pole + x * (1.0 - pole.powi(2)).sqrt();
                }
                lows.iter().sum()
            })
            .collect();
        // There is nothing in music under 20 Hz.
        let k = 1.0 - (-TAU * 20.0 / RATE as f64).exp();
        let x = (0..3).fold(x, |x, _| {
            let mut low = 0.0;
            let over = |x: &f64| {
                low += (x - low) * k;
                x - low
            };
            x.iter().map(over).collect()
        });
        let cases = [
            ("smear", BY_SMEAR, &[2.0, 4.5, 9.0, 20.0, 30.0, 40.0][..]),
            ("pitch", BY_PITCH, &[2.0, 9.0, 40.0]),
            ("turn", BY_TURN, &[9.0]),
            ("room", BY_ROOM, &[2.0, 9.0, 40.0]),
            ("echo", BY_ECHO, &[9.0, 40.0]),
        ];
        for (name, way, spreads) in cases {
            for &spread in spreads {
                let (sound, out) = both(way, spread, &x);
                let side = |sign: f64| -> Vec<f64> {
                    let of = sound.iter().zip(&out);
                    of.map(|(m, s)| m + sign * s).skip(9_600).collect()
                };
                let lean = db(rms(&side(1.0)) / rms(&side(-1.0)));
                assert!(lean.abs() < 0.5, "{name}, {spread} ms: {lean} dB");
            }
        }
    }

    #[test]
    fn parted_by_pitch_a_hit_keeps_its_edge() {
        // How long the top of a click takes to come out, to nineteen
        // parts in twenty: by pitch it is under 3 ms at the longest
        // Spread there is, where the smear strews it over 48 at 9.
        let mut click = vec![0.0; 48_000];
        click[0] = 1.0;
        let last = |way: usize, spread: f64| {
            let out = top(&through(way, spread, &click));
            let all: f64 = out.iter().map(|v| v * v).sum();
            let mut so_far = 0.0;
            let at = out.iter().position(|v| {
                so_far += v * v;
                so_far >= 0.95 * all
            });
            at.unwrap() as f64 * 1_000.0 / RATE as f64
        };
        for spread in [2.0, 9.0, 40.0] {
            let took = last(BY_PITCH, spread);
            assert!(took < 3.0, "{spread} ms: {took} ms");
        }
        assert!(last(BY_SMEAR, 9.0) > 30.0);
    }

    #[test]
    fn by_echo_it_is_the_sound_itself_spread_later() {
        let x = noise(9_600);
        let out = through(BY_ECHO, 9.0, &x);
        assert!(out[432..] == x[..9_600 - 432]);
        assert!(out[..432].iter().all(|v| *v == 0.0));
    }

    #[test]
    fn a_longer_spread_parts_the_pitches_finer() {
        // How many times the sound goes from one side to the other
        // from 200 Hz to 6.4 kHz, five octaves.
        let crossings = |spread: f64| {
            let sides: Vec<bool> = (0..240)
                .map(|k| {
                    let x = tone(200.0 * 2f64.powf(k as f64 / 48.0), 14_400);
                    let out = through(BY_PITCH, spread, &x);
                    let with: f64 = x[9_600..]
                        .iter()
                        .zip(&out[9_600..])
                        .map(|(a, b)| a * b)
                        .sum();
                    with > 0.0
                })
                .collect();
            sides.windows(2).filter(|w| w[0] != w[1]).count()
        };
        let [short, plain, long] = [2.0, 9.0, 40.0].map(crossings);
        assert!((8..=12).contains(&short), "2 ms: {short}");
        assert!(
            plain > short + 4 && long > plain + 8,
            "{short} {plain} {long}"
        );
    }

    #[test]
    fn smeared_it_is_what_it_was_to_the_last_bit() {
        let x = noise(24_000);
        let mut smear = Smear::new(RATE);
        let mut widen = Widen::new(RATE);
        for (i, x) in x.iter().enumerate() {
            // With Spread moved half way, as it is in a song.
            let spread = if i < 12_000 { ms(9.0) } else { ms(23.0) };
            assert_eq!(widen.next(*x, spread, BY_SMEAR), smear.next(*x, spread));
        }
    }

    #[test]
    fn another_way_or_spread_picked_as_it_plays_does_not_click() {
        // A low tone has no top of its own: what is over a kilohertz
        // is what the change made, and none makes more than the smear
        // always has with its Spread moved from end to end.
        let x = tone(110.0, 96_000);
        let cases = [
            ("smear to pitch", (BY_SMEAR, 9.0), (BY_PITCH, 9.0)),
            ("pitch to echo", (BY_PITCH, 9.0), (BY_ECHO, 9.0)),
            ("echo to smear", (BY_ECHO, 9.0), (BY_SMEAR, 9.0)),
            ("smear, moved up", (BY_SMEAR, 2.0), (BY_SMEAR, 40.0)),
            ("echo, moved up", (BY_ECHO, 2.0), (BY_ECHO, 40.0)),
            ("pitch, moved a bit", (BY_PITCH, 9.0), (BY_PITCH, 10.0)),
            ("pitch, moved up", (BY_PITCH, 2.0), (BY_PITCH, 40.0)),
            ("pitch, moved down", (BY_PITCH, 40.0), (BY_PITCH, 2.0)),
            ("echo to turn", (BY_ECHO, 9.0), (BY_TURN, 9.0)),
            ("turn to room", (BY_TURN, 9.0), (BY_ROOM, 9.0)),
            ("room to smear", (BY_ROOM, 9.0), (BY_SMEAR, 9.0)),
            ("room, moved up", (BY_ROOM, 2.0), (BY_ROOM, 40.0)),
        ];
        for (name, from, to) in cases {
            let mut widen = Widen::new(RATE);
            let out: Vec<f64> = x
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let (way, spread) = if i < 48_000 { from } else { to };
                    widen.next(*x, ms(spread), way)
                })
                .collect();
            let peak = |x: &[f64]| x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let over = top(&out);
            let (still, moved) = (peak(&over[40_000..48_000]), peak(&over[48_000..60_000]));
            assert!(moved < still + 0.03, "{name}: {moved} over {still}");
            assert!(peak(&out) < 2.2, "{name}: it jumped to {}", peak(&out));
        }
    }

    #[test]
    fn going_there_and_back_faster_than_a_fade_ends_where_it_was_asked() {
        let x = noise(48_000);
        let mut widen = Widen::new(RATE);
        let out: Vec<f64> = x
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let way = if (4_800..5_000).contains(&i) {
                    BY_PITCH
                } else {
                    BY_ECHO
                };
                widen.next(*x, ms(9.0), way)
            })
            .collect();
        assert!(out[24_000..] == x[24_000 - 432..48_000 - 432]);
    }

    #[test]
    fn it_has_rung_out_in_half_a_second() {
        // What the plugins tell a host their tail is.
        for (name, way) in &WAYS[1..] {
            for hz in [30.0, 110.0, 1_000.0] {
                let mut x = tone(hz, 48_000);
                x.resize(96_000, 0.0);
                let left = db(rms(&through(*way, 40.0, &x)[72_000..]));
                assert!(left < -60.0, "{name}, {hz} Hz: {left} dB");
            }
        }
    }

    #[test]
    fn a_room_is_as_loud_as_the_middle_and_leaves_the_lows_there() {
        let x = noise(96_000);
        for spread in [2.0, 9.0, 40.0] {
            let out = through(BY_ROOM, spread, &x);
            let under = |x: &[f64]| {
                let mut low = 0.0;
                let k = 1.0 - (-TAU * 2_000.0 / RATE as f64).exp();
                let low: Vec<f64> = x
                    .iter()
                    .map(|x| {
                        low += (x - low) * k;
                        low
                    })
                    .collect();
                rms(&low[9_600..])
            };
            let off = db(under(&out) / under(&x));
            assert!(off.abs() < 2.0, "{spread} ms: {off} dB");
            // A note whose wave is thirty times as long as the room.
            let hz = 1_000.0 / (30.0 * spread);
            let low = through(BY_ROOM, spread, &tone(hz, 192_000));
            let low = db(rms(&low[96_000..]) / FRAC_1_SQRT_2);
            assert!(low < -6.0, "{spread} ms, {hz:.1} Hz: {low} dB");
        }
    }

    #[test]
    fn no_way_but_a_turn_touches_the_sound_itself() {
        let x: Vec<f32> = noise(9_600).iter().map(|x| *x as f32).collect();
        for (name, way) in WAYS {
            let mut widen = Widen::new(RATE);
            let same = x.iter().all(|x| {
                widen.next(*x as f64, ms(9.0), way);
                widen.sound([*x, -*x]) == [*x, -*x]
            });
            assert_eq!(same, way != BY_TURN, "{name}");
        }
        // And it is itself again once another is picked and faded to.
        let mut widen = Widen::new(RATE);
        let mut last = 0;
        for (i, x) in x.iter().enumerate() {
            let way = if i < 4_800 { BY_TURN } else { BY_ROOM };
            widen.next(*x as f64, ms(9.0), way);
            if widen.sound([*x; 2]) != [*x; 2] {
                last = i;
            }
        }
        assert!((5_000..5_800).contains(&last), "{last}");
    }

    #[test]
    fn a_reset_leaves_nothing_ringing() {
        for (name, way) in WAYS {
            let mut widen = Widen::new(RATE);
            for x in noise(4_800) {
                widen.next(x, 400.0, way);
            }
            widen.reset();
            let left: f64 = (0..4_800).map(|_| widen.next(0.0, 400.0, way).abs()).sum();
            assert_eq!(left, 0.0, "{name}");
        }
    }

    #[test]
    fn every_way_holds_at_every_rate() {
        for rate in [44_100.0f32, 88_200.0, 192_000.0] {
            for (name, way) in WAYS[EVEN].iter().copied() {
                let mut widen = Widen::new(rate);
                let n = rate as usize;
                let out: Vec<f64> = (0..n)
                    .map(|i| {
                        let x = (TAU * 1_000.0 * i as f64 / rate as f64).sin();
                        widen.next(x, 0.04 * rate as f64, way)
                    })
                    .collect();
                let off = db(rms(&out[n / 2..]) / FRAC_1_SQRT_2);
                assert!(off.abs() < 0.05, "{name} at {rate}: {off} dB");
            }
        }
    }
}
