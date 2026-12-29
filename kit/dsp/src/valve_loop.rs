//! A valve oscillator that can quench itself: a tank kept ringing by
//! the kit's valve, whose grid, driven past where it conducts, charges
//! a capacitor that pushes the valve's resting point down while a
//! leak lets it back up. Held gently that steadies the swing; pushed,
//! the grid charges faster than the tank can follow, the valve is
//! driven past cutoff, the swing dies and builds again out of
//! whatever is in the tank: squegging.
//!
//! It can be quenched from outside as well (`set_quench`), as a
//! superregenerative receiver with a separate quench is: cut off and
//! let go again in time, so that when it swings is the clock's and how
//! far is the sound's.
//!
//! Quench was built on it, where every note is two of these; it came
//! to the kit when a second plugin wanted the same loop with a sound
//! going into its tank (Tickler).

use crate::{Tube, TubeShape, tube_curve};

/// How far up its curve the valve's grid starts to draw current, as
/// the kit's valve has it.
pub const CONDUCTS: f64 = 0.5;

/// The deepest the grid's capacitor can charge, on the valve's own
/// scale: far past where any stage has cut off.
pub const DEEPEST: f64 = 8.0;

/// The least a tank is tuned to ring for, in its own swings: below
/// this it would hardly be tuned at all.
pub const LEAST_Q: f64 = 2.0;

/// The quietest swing the trim listens to, the most it may trim the
/// tank by either way, and how much of what it hears in one swing it
/// takes: a little, so a swing settles on its pitch in a few dozen
/// swings and no single odd one is heard.
const TRIMS_FROM: f64 = 1e-3;
const MOST_TRIM: f64 = 1.06;
const TRIM_PULL: f64 = 0.3;

/// The valve's own hiss into the tank: what a quenched swing builds
/// out of again, about 100 dB under a full swing.
pub const HISS: f64 = 1e-5;

/// How far down a separate quench pushes the valve's resting point at
/// its deepest, on the valve's own scale: far enough that the edge is
/// out of reach however hard the tank drives it.
pub const QUENCHED: f64 = 5.0;

// Where the tank is tuned before it is told.
const FIRST_HZ: f32 = 220.0;

/// How sharply a starved plate meets what its cathode emits: a
/// cathode gives what is asked of it until it has no more, so the
/// plate rises as the curve has it nearly to the most and then stops.
/// `held_under` works its power out by squares and roots, so it is
/// written there as well: change both.
pub const EMISSION_KNEE: f64 = 6.0;

/// `x` held under `most`, softly, as a starved plate holds it.
#[inline]
pub fn held_under(x: f64, most: f64) -> f64 {
    // The sixth power and its root by squares and cube roots, which
    // cost a fraction of a power taken whole on every sample of every
    // voice.
    let r = x / most;
    let r2 = r * r;
    let over = r2 * r2 * r2;
    x / (1.0 + over).cbrt().sqrt()
}

/// The loop gain a valve resting at `bias` gives a small swing, at
/// Regeneration `regen` (1 is the edge): the slope of its curve there.
pub fn loop_gain(regen: f64, bias: f64, grid: f32, stage: usize) -> f64 {
    let d = 1e-3;
    let slope = (tube_curve((bias + d) as f32, grid, stage) as f64
        - tube_curve((bias - d) as f32, grid, stage) as f64)
        / (2.0 * d);
    regen * slope
}

/// How sharply the tank at `hz` is tuned for a ring of `ring_ms`.
pub fn tank_q(ring_ms: f64, hz: f64) -> f64 {
    (std::f64::consts::PI * hz * ring_ms * 1e-3 / 1000f64.ln()).max(LEAST_Q)
}

/// How long the tank at `hz` takes to follow a change, in seconds: its
/// ring to fall 60 dB, or the least a tank is tuned to, which is the
/// longer.
pub fn follows_in(ring_ms: f64, hz: f64) -> f64 {
    let q = tank_q(ring_ms, hz);
    q / (std::f64::consts::PI * hz)
}

/// One valve oscillator: the tank, the valve that keeps it going, and
/// the grid's capacitor and its leak. Runs at whatever rate the
/// oversampler asks, so it is `Copy` and retunes itself.
///
/// What it keeps between samples is in doubles: a quenched note builds
/// again out of a hiss 100 dB down, and in singles that hiss would be
/// lost against the larger numbers it is added to.
#[derive(Clone, Copy)]
pub struct ValveLoop {
    rate: f32,
    hz: f32,
    ring_ms: f32,
    // The tank, a band-pass tuned a little above the note so that its
    // lead makes up the sample the loop is late by, and what makes up
    // its loss there so the edge is at Regeneration 100%.
    a1: f64,
    a2: f64,
    a3: f64,
    k: f64,
    make_up: f64,
    s1: f64,
    s2: f64,
    v: f64,
    // The trim that keeps the swing on the key, and what it is worked
    // out from: the samples since the last rising crossing of nought,
    // where in its sample that crossing fell, and the most the tank
    // swung since.
    trim: f64,
    since: f64,
    crossed: Option<f64>,
    swung: f64,
    // The grid's capacitor: 0 at rest, negative as it charges.
    pub charge: f64,
    leak_s: f64,
    charge_s: f64,
    rest: f64,
    seed: u32,
    // Where the hiss starts from.
    first: u32,
    tube: Tube,
    // The most current the cathode can give, on the plate's own scale:
    // unbounded for a cathode at its working heat.
    emission: f64,
    // What the plate last gave the tank, held under the emission.
    plate: f64,
    // How far down a separate quench holds the valve now.
    quench: f64,
}

/// How far down a separate quench holds the valve `turn` of the way
/// through its round, from 0 to 1: least at the middle, where the
/// valve is as it would be with none, and most at the ends. A raised
/// cosine, so nothing it does is a click of its own.
#[inline]
pub fn quench_at(turn: f64) -> f64 {
    QUENCHED * 0.5 * (1.0 + (std::f64::consts::TAU * turn).cos())
}

impl ValveLoop {
    pub fn new(rate: f32, seed: u32) -> Self {
        let mut made = Self {
            rate,
            hz: FIRST_HZ,
            ring_ms: 20.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            k: 1.0,
            make_up: 1.0,
            s1: 0.0,
            s2: 0.0,
            v: 0.0,
            trim: 1.0,
            since: 0.0,
            crossed: None,
            swung: 0.0,
            charge: 0.0,
            leak_s: 0.1,
            charge_s: 0.002,
            rest: 0.0,
            seed: seed.max(1),
            first: seed.max(1),
            tube: Tube::new(rate),
            emission: f64::INFINITY,
            plate: 0.0,
            quench: 0.0,
        };
        made.tune();
        made
    }

    /// Tunes the tank to `hz` with a ring of `ring_ms`.
    #[inline]
    pub fn set_note(&mut self, hz: f32, ring_ms: f32) {
        if hz != self.hz || ring_ms != self.ring_ms {
            self.hz = hz;
            self.ring_ms = ring_ms;
            self.tune();
        }
    }

    /// The leak and the charge, in seconds, and the valve's own Bias,
    /// which moves where its grid starts to draw.
    #[inline]
    pub fn set_grid(&mut self, leak_s: f64, charge_s: f64, rest: f64) {
        self.leak_s = leak_s.max(1e-4);
        self.charge_s = charge_s.max(1e-5);
        self.rest = rest;
    }

    /// The most the plate can swing, as a cathode not yet at its heat
    /// can give no more current than it emits: a starved valve. The
    /// plate follows its curve nearly to it and then stops
    /// (`held_under`), so a loop starved this far swings lower and
    /// flatter at the top. `f64::INFINITY`, where it starts,
    /// is a cathode at its working heat and the loop as it always was.
    #[inline]
    pub fn set_emission(&mut self, most: f64) {
        self.emission = if most.is_nan() {
            f64::INFINITY
        } else {
            most.max(1e-6)
        };
    }

    /// How far down a quench from outside holds the valve's resting
    /// point, beside what its own grid does: `quench_at` a clock's turn,
    /// told every sample or few. A receiver quenched so builds afresh
    /// each round out of what is in its tank, and how far it gets before
    /// the round is over is what it heard. Nought, where it starts, is
    /// no such quench, and the loop as it always was.
    #[inline]
    pub fn set_quench(&mut self, down: f64) {
        self.quench = down.clamp(0.0, QUENCHED);
    }

    #[inline]
    pub fn set_tube(&mut self, shape: TubeShape, turns: u8) {
        self.tube.set(shape);
        self.tube.turns(turns);
    }

    #[inline]
    fn tune(&mut self) {
        let rate = self.rate as f64;
        let hz = (self.hz as f64).min(rate * 0.45);
        let q = tank_q(self.ring_ms as f64, hz);
        // The loop is one sample late: a band-pass tuned above the
        // note leads there by just as much, so the loop comes round in
        // step at the note itself.
        let late = (std::f64::consts::TAU * hz / rate).tan();
        let above = (late + (late * late + 4.0 * q * q).sqrt()) / (2.0 * q);
        let centre = (hz * above * self.trim).min(rate * 0.49);
        let g = (std::f64::consts::PI * centre / rate).tan();
        let k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
        self.k = k;
        // Off its centre the band-pass passes a little less; make that
        // up so a loop gain of one is Regeneration 100% at any pitch.
        self.make_up = (1.0 + late * late).sqrt();
    }

    pub fn reset(&mut self) {
        (self.s1, self.s2, self.v, self.charge) = (0.0, 0.0, 0.0, 0.0);
        self.quench = 0.0;
        self.plate = 0.0;
        (self.since, self.crossed, self.swung) = (0.0, None, 0.0);
        if self.trim != 1.0 {
            self.trim = 1.0;
            self.tune();
        }
        self.tube.reset();
    }

    /// As it was when it was made, its hiss too. `reset` leaves the hiss
    /// running, so that no two notes of an instrument start on the same.
    pub fn restart(&mut self) {
        self.reset();
        self.seed = self.first;
    }

    // Each time the swing comes up through nought: how long the swing
    // just gone took against the note's own period, and the tank
    // trimmed toward it. The grid's charge ripples at the note's own
    // rate, and in a loosely tuned tank that pulls the note flat, as
    // much as 40 cents on a low key driven hard; a tank is trimmed
    // until it plays the note, and this does so as it plays. Only a
    // swing clear of the hiss is listened to, so a quenched note
    // keeps the trim it had.
    #[inline]
    fn listen(&mut self, was: f64) {
        self.since += 1.0;
        self.swung = self.swung.max(self.v.abs());
        if !(was <= 0.0 && self.v > 0.0) {
            return;
        }
        let at = was / (was - self.v);
        let period = self.rate as f64 / self.hz as f64;
        if let Some(before) = self.crossed {
            let took = self.since + at - before;
            let off = took / period;
            if self.swung > TRIMS_FROM && (0.7..1.4).contains(&off) {
                self.trim = (self.trim * off.powf(TRIM_PULL)).clamp(1.0 / MOST_TRIM, MOST_TRIM);
                self.tune();
            }
        }
        self.crossed = Some(at);
        self.since = 0.0;
        self.swung = 0.0;
    }

    /// Strikes the tank: it swings by about `amount` at once.
    #[inline]
    pub fn strike(&mut self, amount: f64) {
        self.s1 += 2.0 * amount / self.k;
    }

    /// What the plate last gave the tank: the valve's own current,
    /// with every harmonic its curve and its emission put there, which
    /// the tank then mostly takes out again.
    #[inline]
    pub fn plate(&self) -> f64 {
        self.plate
    }

    /// The tank's last swing.
    #[inline]
    pub fn swing(&self) -> f64 {
        self.v
    }

    /// How far up its curve the valve is reached at `regen`, as `Need`
    /// wants it.
    #[inline]
    pub fn reach(&self, regen: f32) -> f32 {
        self.tube
            .reach((regen as f64 * self.v) as f32, self.rests() as f32)
    }

    // Where the grid's charge and a quench from outside have put the
    // valve's resting point.
    #[inline]
    fn rests(&self) -> f64 {
        self.charge - self.quench
    }

    // The valve's hiss: a seeded noise, so two runs are the same.
    #[inline]
    fn hiss(&mut self) -> f64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x as f64 / u32::MAX as f64 * 2.0 - 1.0) * HISS
    }

    /// One sample: `into` is what is put into the tank beside the
    /// valve (a key's strike, or a sound coming in) and `regen` how
    /// hard the tank drives the grid.
    #[inline]
    pub fn next(&mut self, into: f64, regen: f64) -> f64 {
        let grid = regen * self.v;
        let plate = self.tube.plate(grid as f32, self.rests() as f32) as f64;
        let plate = match self.emission.is_finite() {
            true => held_under(plate, self.emission),
            false => plate,
        };
        self.plate = plate;
        let into = plate * self.make_up + into + self.hiss();
        let v3 = into - self.s2;
        let v1 = self.a1 * self.s1 + self.a2 * v3;
        let v2 = self.s2 + self.a2 * self.s1 + self.a3 * v3;
        self.s1 = 2.0 * v1 - self.s1;
        self.s2 = 2.0 * v2 - self.s2;
        let was = self.v;
        self.v = v1 * self.k;
        self.listen(was);
        // The grid draws once it is pushed past where it conducts,
        // and the charge leaks away whatever it does.
        let drawn = (grid + self.rests() + self.rest - CONDUCTS).max(0.0);
        let dt = 1.0 / self.rate as f64;
        self.charge += (-drawn / self.charge_s - self.charge / self.leak_s) * dt;
        self.charge = self.charge.clamp(-DEEPEST, 0.0);
        self.v
    }
}

impl crate::Bend for ValveLoop {
    #[inline]
    fn retune(&mut self, rate: f32) {
        // The time since the last crossing is counted in samples, and
        // read against the key, so it is counted again in the new
        // ones: from the crossing, `at` of the way into its sample, to
        // the end of the step now done, half a sample past the last.
        if let Some(at) = self.crossed {
            let shorter = (rate / self.rate) as f64;
            let gone = self.since + 1.5 - at;
            self.since = gone * shorter - 1.5 + at;
        }
        self.rate = rate;
        self.tune();
        self.tube.retune(rate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // A loop pushed to quench: Quench's own grid, with Regeneration at
    // five times the edge.
    fn pushed(rate: f32) -> ValveLoop {
        let mut made = ValveLoop::new(rate, 7);
        made.set_note(220.0, 15.0);
        made.set_grid(0.15, 0.002, 0.0);
        made.set_tube(TubeShape::default(), 1);
        made
    }

    // `seconds` of the loop with a tone at `hz` as loud as `level` put
    // into its tank, the first second left out: how many times a
    // second its swing builds past 0.3 from under 0.05, and the least
    // and the most its swing came to, each over the last 20 ms.
    fn pulses(mut lp: ValveLoop, rate: f32, regen: f64, hz: f64, level: f64) -> (f64, f64, f64) {
        let seconds = 6.0;
        let n = (rate * seconds) as usize;
        let skip = rate as usize;
        let fall = (-1.0 / (0.02 * rate as f64)).exp();
        let (mut env, mut most, mut least) = (0.0f64, 0.0f64, f64::MAX);
        let (mut builds, mut up) = (0, false);
        for i in 0..n {
            let x = level * (std::f64::consts::TAU * hz * i as f64 / rate as f64).sin();
            let v = lp.next(x, regen);
            env = v.abs().max(env * fall);
            if i < skip {
                continue;
            }
            most = most.max(env);
            least = least.min(env);
            if !up && env > 0.3 {
                builds += 1;
                up = true;
            }
            if up && env < 0.05 {
                up = false;
            }
        }
        (builds as f64 / (seconds - 1.0) as f64, least, most)
    }

    #[test]
    fn under_the_edge_it_is_a_tuned_tank_that_rings_out() {
        let at = |hz: f64| pulses(pushed(RATE), RATE, 0.5, hz, 0.01).2;
        let (on, off) = (at(220.0), at(880.0));
        assert!(on > 4.0 * off, "at its pitch {on}, two octaves up {off}");
        let (builds, _, most) = pulses(pushed(RATE), RATE, 0.5, 220.0, 0.0);
        assert_eq!(builds, 0.0);
        assert!(most < 1e-3, "with nothing put in it swings to {most}");
    }

    #[test]
    fn pushed_it_quenches_and_builds_again_on_its_own() {
        let (rate, least, most) = pulses(pushed(RATE), RATE, 5.0, 220.0, 0.0);
        assert!((2.0..12.0).contains(&rate), "{rate} builds a second");
        assert!(least < 0.01 * most, "it falls to {least} of {most}");
    }

    #[test]
    fn a_sound_at_its_pitch_makes_it_build_sooner() {
        let alone = pulses(pushed(RATE), RATE, 5.0, 220.0, 0.0).0;
        let quiet = pulses(pushed(RATE), RATE, 5.0, 220.0, 1e-3).0;
        let louder = pulses(pushed(RATE), RATE, 5.0, 220.0, 1e-2).0;
        assert!(quiet > alone * 1.1, "{quiet} a second against {alone}");
        assert!(louder > quiet * 1.05, "{louder} a second against {quiet}");
    }

    #[test]
    fn a_sound_far_from_its_pitch_leaves_it_building_as_it_would() {
        let alone = pulses(pushed(RATE), RATE, 5.0, 220.0, 0.0).0;
        let far = pulses(pushed(RATE), RATE, 5.0, 660.0, 1e-2).0;
        assert!(
            (far - alone).abs() <= alone * 0.1,
            "{far} a second against {alone}"
        );
    }

    #[test]
    fn a_loud_sound_at_its_pitch_holds_it_up() {
        // Alone it falls to under a hundredth of its most; here the
        // sound keeps the tank swinging through every quench.
        let (_, least, most) = pulses(pushed(RATE), RATE, 5.0, 220.0, 0.1);
        assert!(least > 0.05 * most, "it falls to {least} of {most}");
    }

    #[test]
    fn told_another_rate_it_quenches_at_the_same_pace() {
        use crate::Bend;
        let here = pulses(pushed(RATE), RATE, 5.0, 220.0, 0.0).0;
        let mut there = pushed(RATE);
        there.retune(2.0 * RATE);
        let twice = pulses(there, 2.0 * RATE, 5.0, 220.0, 0.0).0;
        assert!(
            (twice - here).abs() <= here * 0.2,
            "{twice} a second at twice the rate, {here} here"
        );
    }

    // Four seconds of a loop quenched from outside `hz` times a second,
    // with a tone at `tone` as loud as `level` put into its tank and its
    // grid quick to recover: the most its swing came to in each round,
    // the first second left out.
    fn rounds(hz: f64, tone: f64, level: f64) -> Vec<f64> {
        let mut lp = pushed(RATE);
        lp.set_grid(0.005, 0.002, 0.0);
        let n = (RATE * 4.0) as usize;
        let mut most = vec![0.0f64; (4.0 * hz) as usize + 1];
        for i in 0..n {
            let at = i as f64 / RATE as f64;
            lp.set_quench(quench_at((at * hz).fract()));
            let x = level * (std::f64::consts::TAU * tone * at).sin();
            let round = &mut most[(at * hz) as usize];
            *round = round.max(lp.next(x, 1.5).abs());
        }
        most[hz as usize..(4.0 * hz) as usize].to_vec()
    }

    #[test]
    fn quenched_from_outside_it_builds_once_a_round_as_far_as_what_it_hears() {
        let mean = |v: Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
        for hz in [8.0, 20.0] {
            let alone = mean(rounds(hz, 220.0, 0.0));
            let quiet = mean(rounds(hz, 220.0, 1e-3));
            let louder = mean(rounds(hz, 220.0, 1e-2));
            let far = mean(rounds(hz, 880.0, 1e-3));
            // Out of its hiss alone it gets nowhere before the round is
            // over; a tone 60 dB down at its pitch brings it hundreds of
            // times as far, one ten times as loud further yet, and as
            // loud a tone two octaves off next to nothing.
            assert!(quiet > 300.0 * alone, "{hz} Hz: {quiet} against {alone}");
            assert!(louder > 2.0 * quiet, "{hz} Hz: {louder} against {quiet}");
            assert!(quiet > 50.0 * far, "{hz} Hz: {quiet} against {far} far off");
        }
    }

    #[test]
    fn started_again_it_is_a_new_one_and_only_then_is_its_hiss_the_same() {
        let play = |tank: &mut ValveLoop| -> Vec<u64> {
            let one = |_| tank.next(0.0, 1.2).to_bits();
            (0..2000).map(one).collect()
        };
        let mut tank = ValveLoop::new(48_000.0, 7);
        let first = play(&mut tank);
        tank.reset();
        assert_ne!(play(&mut tank), first, "each note has its own hiss");
        tank.restart();
        assert_eq!(play(&mut tank), first);
    }

    #[test]
    fn a_quench_that_is_not_there_is_the_loop_as_it_was_to_the_bit() {
        let mut was = pushed(RATE);
        let mut now = pushed(RATE);
        for i in 0..20_000 {
            let x = 0.01 * (i as f64 * 0.03).sin();
            now.set_quench(0.0);
            assert_eq!(was.next(x, 5.0).to_bits(), now.next(x, 5.0).to_bits());
        }
        assert_eq!(quench_at(0.5), 0.0);
        assert_eq!(quench_at(0.0), QUENCHED);
    }

    // A steady loop at Regeneration `regen` with its plate held under
    // `most`: its swing over the last half of two seconds, the most
    // and how much of the plate's current lies in its third harmonic
    // against its first.
    fn steady(most: f64, regen: f64) -> (f64, f64) {
        let mut lp = ValveLoop::new(RATE, 3);
        lp.set_note(220.0, 30.0);
        lp.set_grid(0.01, 0.002, 0.0);
        lp.set_tube(TubeShape::default(), 1);
        lp.set_emission(most);
        lp.strike(0.2);
        let n = (2.0 * RATE) as usize;
        let both: Vec<(f64, f64)> = (0..n)
            .map(|_| (lp.next(0.0, regen), lp.plate()))
            .skip(n / 2)
            .collect();
        let most_swing = both.iter().fold(0.0f64, |m, v| m.max(v.0.abs()));
        let tail: Vec<f64> = both.iter().map(|v| v.1).collect();
        let at = |k: f64| {
            let w = std::f64::consts::TAU * 220.0 * k / RATE as f64;
            let (c, s) = tail.iter().enumerate().fold((0.0, 0.0), |(c, s), (i, v)| {
                (c + v * (w * i as f64).cos(), s + v * (w * i as f64).sin())
            });
            (c * c + s * s).sqrt()
        };
        (most_swing, at(3.0) / at(1.0))
    }

    #[test]
    fn a_starved_cathode_holds_the_swing_lower_and_flatter() {
        let (whole, whole_third) = steady(f64::INFINITY, 1.6);
        let (starved, starved_third) = steady(0.05, 1.6);
        assert!(starved < 0.5 * whole, "starved {starved}, whole {whole}");
        assert!(
            starved_third > 1.4 * whole_third,
            "third harmonic starved {starved_third}, whole {whole_third}"
        );
    }

    #[test]
    fn a_starved_plate_follows_its_curve_nearly_to_the_most_and_stops() {
        assert!((held_under(0.1, 1.0) - 0.1).abs() < 1e-6);
        assert!((held_under(-0.5, 1.0) + 0.5).abs() < 2e-3);
        assert!(held_under(10.0, 1.0) < 1.0 && held_under(10.0, 1.0) > 0.999);
        assert!(held_under(-10.0, 0.2) > -0.2);
    }

    #[test]
    fn a_cathode_at_its_heat_is_the_loop_as_it_was() {
        let mut was = pushed(RATE);
        let mut now = pushed(RATE);
        now.set_emission(f64::INFINITY);
        for i in 0..20_000 {
            let x = 0.01 * (i as f64 * 0.03).sin();
            assert_eq!(was.next(x, 5.0).to_bits(), now.next(x, 5.0).to_bits());
        }
    }

    #[test]
    fn the_tank_is_tuned_by_its_ring_and_never_less_than_twice() {
        let q = tank_q(15.0, 220.0);
        assert_eq!(q, LEAST_Q, "a short ring at a low pitch is the least");
        assert_eq!(tank_q(3.0, 40.0), LEAST_Q);
        let long = tank_q(100.0, 1000.0);
        assert!((long - 45.479).abs() < 1e-2, "{long}");
    }
}
