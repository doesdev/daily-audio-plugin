//! Cone Rider: the sides ride a loudspeaker cone that the middle's
//! bass moves. The cone is a mass on a spring, filled by the middle
//! (or by another track), and stopped softly at the end of its travel.
//! Whatever rides it comes from a little nearer as it moves out and a
//! little further as it moves back, so its pitch bends in time with
//! the bass: the Doppler of a single full range speaker, put only on
//! the stereo image. The middle, and so the sound in mono, comes out
//! as it went in.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Bend, Delay, FLOOR, Filters, Follow, LevelPair, MOST, Match, MidSide,
    OF_MIDDLE, Oversampled, Smooth, Svf, pole,
};

// Indexes into PARAMS, for `Block`.
pub const THROW: usize = 0;
pub const PUSH: usize = 1;
pub const CONE: usize = 2;
pub const DAMPING: usize = 3;
pub const RIDES: usize = 4;
pub const MIX: usize = 5;
pub const BYPASS: usize = 6;
pub const MATCH: usize = 7;
pub const BALANCE: usize = 8;
pub const LISTEN: usize = 9;
pub const KEY: usize = 10;
pub const OVERSAMPLING: usize = 11;
pub const RENDER: usize = 12;
pub const GAIN_IN: usize = 13;
pub const OUTPUT: usize = 14;
pub const LEVEL_LINK: usize = 15;
pub const GUARD: usize = 16;
pub const BANDS: usize = 17;
pub const KEY_OF: usize = 29;
pub const KEY_FROM: usize = 30;
pub const KEY_TO: usize = 31;
pub const KEY_HEAR: usize = 32;
pub const SLOPE: usize = 33;
pub const SIDES_MAKEUP: usize = 34;
pub const SIDES_TAKEN: usize = 37;
pub const SIDES_HIGHER: usize = 38;
pub const FILTERS: usize = 35;
pub const PLAYED: usize = 36;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const TRAVEL: usize = 2;
pub const REACH: usize = 3;

// What rides the cone.
pub const SIDES: usize = 0;
pub const BOTH: usize = 1;

/// The speed of sound in air at room temperature, in metres a second.
pub const SOUND: f32 = 343.0;
/// The most Throw there is, in centimetres. At 16 cm a 60 Hz bass that
/// fills the cone bends what rides it by about three semitones.
pub const MOST_THROW: f32 = 16.0;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// The reach meter holds its peak this long, so the picture can read
// it at the rate an editor redraws.
const REACH_HOLD_MS: f32 = 60.0;

/// How much the cone rings at its resonance, as a filter's Q, for
/// Damping as a part from nought to one: fully damped it is 0.5 and
/// does not ring at all, undamped 5.
pub fn q_of(damping: f32) -> f32 {
    0.5 * 10f32.powf(1.0 - damping.clamp(0.0, 1.0))
}

/// Where the cone sits, from -1 (all the way back) to 1 (all the way
/// out), for a mass on a spring with its resonance at `hz` and its
/// ring `q`, pushed by `push` (a gain). Below the resonance it goes
/// as far as it is pushed; above, 12 dB an octave less. Its
/// suspension stops it softly at the end of its travel.
#[derive(Debug, Clone, Copy)]
pub struct Cone {
    svf: Svf,
}

impl Cone {
    pub fn new(rate: f32) -> Self {
        Self {
            svf: Svf::new(rate),
        }
    }

    pub fn set(&mut self, hz: f32, q: f32) {
        self.svf.set(hz, q);
    }

    pub fn reset(&mut self) {
        self.svf.reset();
    }

    #[inline]
    pub fn next(&mut self, x: f32, push: f32) -> f32 {
        (self.svf.next(x).low * push).tanh()
    }
}

/// How far a steady note at `hz` of size `size` moves a cone at
/// `cone` hertz ringing `q`, pushed by `push`: the farthest it goes
/// each way, from nought to one, the end of its travel. A mass on a
/// spring, then the suspension.
pub fn reach_at(hz: f32, size: f32, cone: f32, q: f32, push: f32) -> f32 {
    let r = hz / cone;
    let gain = 1.0 / ((1.0 - r * r).powi(2) + (r / q).powi(2)).sqrt();
    (size * gain * push).tanh()
}

/// How far, in cents either way, a note at `hz` moving the cone
/// `reach` of its travel bends what rides it, with `throw` in
/// centimetres: the cone's fastest speed over the speed of sound.
pub fn cents_at(hz: f32, throw: f32, reach: f32) -> f32 {
    let speed = std::f32::consts::TAU * hz * throw * 0.01 * reach;
    1200.0 * (1.0 + speed / SOUND).log2()
}

/// How many plain samples late anything that rides is at rest: enough
/// that the cone at the end of the most throw toward the listener is
/// still behind now. Everything else waits as long.
pub fn rest_of(rate: f32) -> usize {
    (MOST_THROW * 0.01 / SOUND * rate).ceil() as usize + 1
}

/// How long each of a rider's rings is at `rate`: room for twice the
/// rest at the fastest rate there is, and the four points read, made
/// a power of two so a read wraps round with a mask, not a division.
pub fn ring_of(rate: f32) -> usize {
    (2 * rest_of(rate) * (1 << MOST) + 8).next_power_of_two()
}

/// What rides the cone: a delay read nearer as the cone comes out and
/// further as it goes back. It runs at whatever rate keeps the bend
/// from folding back, and at rest it is a whole number of samples
/// late, so a still cone is only a delay.
///
/// The delay's memory is not in here but on the heap, in two rings the
/// plugin holds, so what the oversampler copies about (and builds on
/// the audio thread when the rate changes) is small. The oversampler
/// runs two of a rider at once while it changes rate, each at its own
/// rate, so each needs a ring of its own: the copy that takes over is
/// told that it is one, and takes the ring the other is not using.
#[derive(Debug, Clone, Copy)]
pub struct Rider {
    // The plain rate, and how many times that this one runs at.
    rate: f32,
    times: f32,
    rest: f32,
    len: usize,
    slot: usize,
    at: usize,
}

impl Rider {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            times: 1.0,
            rest: rest_of(rate) as f32,
            len: ring_of(rate),
            slot: 0,
            at: 0,
        }
    }

    /// One sample, with the cone brought `ahead` seconds of sound
    /// nearer than where it rests (less than nought: further away).
    /// `rings` is the two rings, `ring_of` long each.
    #[inline]
    pub fn next(&mut self, rings: &mut [f32], x: f32, ahead: f32) -> f32 {
        let len = self.len;
        let ring = &mut rings[self.slot * len..(self.slot + 1) * len];
        ring[self.at] = x;
        let late = (self.rest - ahead * self.rate) * self.times;
        let late = late.clamp(1.0, (len - 3) as f32);
        let whole = late as usize;
        let part = late - whole as f32;
        let at = self.at;
        let wrap = len - 1;
        let back = |n: usize| ring[(at + len - n) & wrap];
        let (y0, y1, y2, y3) = (
            back(whole - 1),
            back(whole),
            back(whole + 1),
            back(whole + 2),
        );
        self.at = (self.at + 1) & wrap;
        hermite(y0, y1, y2, y3, part)
    }
}

impl Bend for Rider {
    fn retune(&mut self, rate: f32) {
        self.times = rate / self.rate;
    }

    fn copied(&mut self) {
        self.slot = 1 - self.slot;
    }

    // Its ring is not in it, so the one it changes to starts with
    // another sound: as far back as it ever reads has to go in first.
    fn takes_in(&self) -> usize {
        2 * self.rest as usize + 4
    }
}

/// Four points' curve between the middle two, at `t` from nought (at
/// `y1`) to one (at `y2`): smooth through each sample, and exactly the
/// sample at nought.
#[inline]
pub fn hermite(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + y1
}

/// The rate Auto wants, as a power of two, for a cone whose ride is
/// moving `speed` (seconds of delay a second): plain while it is
/// still, and more the faster it bends.
pub fn wanted(speed: f32) -> usize {
    match speed {
        s if s < 1e-5 => 0,
        s if s < 0.01 => 1,
        s if s < 0.05 => 2,
        _ => 3,
    }
}

/// Auto for one thing that rides: the rate `wanted` asks for while
/// it is moving and there is something riding, taken up at once and
/// let go a step at a time, a quarter of a second after it is not
/// needed. A silent half, or a still one, runs at the plain rate.
#[derive(Debug, Clone, Copy)]
pub struct Pace {
    rate: f32,
    fall: f32,
    speed: f32,
    size: f32,
    last: f32,
    log2: usize,
    calm: u32,
}

impl Pace {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            fall: pole(50.0, rate),
            speed: 0.0,
            size: 0.0,
            last: 0.0,
            log2: 0,
            calm: 0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.rate);
    }

    /// The rate for a sample `x` riding a cone `ahead` seconds near.
    #[inline]
    pub fn next(&mut self, x: f32, ahead: f32) -> usize {
        self.speed = ((ahead - self.last).abs() * self.rate).max(self.speed * self.fall);
        self.size = x.abs().max(self.size * self.fall);
        self.last = ahead;
        let want = match self.size > FLOOR {
            true => wanted(self.speed),
            false => 0,
        };
        if want >= self.log2 {
            (self.log2, self.calm) = (want, 0);
        } else {
            self.calm += 1;
            if self.calm as f32 >= self.rate * 0.25 {
                (self.log2, self.calm) = (self.log2 - 1, 0);
            }
        }
        self.log2
    }
}

pub struct ConeRider {
    rate: f32,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    // The corner and the slope of the guard for bass on the sides, where a render at
    // its best does it with no turn of phase; nought where not.
    guard_start: (f32, usize),
    levels: LevelPair,
    ride_mid: Smooth,
    throw: Smooth,
    matcher: Match,
    follow: Follow,
    halves: MidSide,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    cone: Cone,
    sides: Oversampled<Rider>,
    middle: Oversampled<Rider>,
    // Each rider's two rings, one after the other.
    side_rings: Vec<f32>,
    mid_rings: Vec<f32>,
    waiting: [Delay; 2],
    // Auto's choice: how fast the ride has bent lately, and how long it
    // has wanted less than it has.
    paces: [Pace; 2],
    reach: f32,
    reach_fall: f32,
}

impl Plugin for ConeRider {
    // A delay moved by a sound: a modulation effect.
    const CATEGORY: kit::Category = kit::Category::Modulation;
    const INFO: &'static Info = &Info {
        name: "Cone Rider",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The sides ride a speaker cone the middle's bass moves",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.cone-rider",
        vst3_processor: [0xD02B_28E5, 0xEF04_FC06, 0xCD8A_7B8C, 0x7D70_B26D],
        vst3_controller: [0x0167_E424, 0x67E1_BB92, 0xD12D_CAE5, 0xEE84_FF11],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 536),
        min_size: (615, 402),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "throw", "Throw", "Cone", (0.0, MOST_THROW as f64, 2.0), "cm")
            // The small throws are the subtle ones, so they get most of
            // the travel; 2 cm sits halfway.
            .skew(3.0)
            .decimals(2)
            .about("How far the cone travels either way when it is filled: the further, the more what rides it bends"),
        range(1, "push", "Push", "Cone", (-24.0, 24.0, 0.0), "dB")
            .decimals(1)
            .about("How hard the middle's bass pushes the cone toward the end of its travel"),
        range(2, "cone", "Cone", "Cone", (20.0, 400.0, 80.0), "Hz")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("The cone's resonance: notes below it move it fully, notes above far less"),
        range(3, "damping", "Damping", "Cone", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How much the cone is held from ringing at its resonance"),
        list(4, "rides", "Rides", "Cone", &["Sides", "Both"], SIDES)
            .about("What rides the cone: the sides alone, leaving mono untouched, or the whole sound"),
        kit::mix(5),
        // Ids 6 to 9 are the meters'.
        kit::bypass(10),
        kit::level_match(11),
        kit::balance(12),
        kit::listen(13),
        kit::key(14),
        kit::oversampling(15),
        kit::render_quality(16),
        kit::input_level(17),
        kit::output_level(18),
        kit::level_link(19),
        kit::sides_from(20),
        kit::band_count(21),
        kit::band_border(22, 1),
        kit::band_border(23, 2),
        kit::band_border(24, 3),
        kit::band_border(25, 4),
        kit::band_border(26, 5),
        kit::band_mix(27, 1),
        kit::band_mix(28, 2),
        kit::band_mix(29, 3),
        kit::band_mix(30, 4),
        kit::band_mix(31, 5),
        kit::band_mix(32, 6),
        kit::key_half(33),
        kit::key_from(34),
        kit::key_to(35),
        kit::key_hear(36),
        kit::sides_slope(37),
        kit::sides_makeup(38),
        kit::filters(39),
        kit::play_best(40),
        kit::sides_taken(41),
        kit::sides_higher(42),
    ];

    // A sidechain: another track's bass can move the cone.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(6, "input", "In"),
        meter(7, "level", "Out"),
        meter(8, "travel", "Travel").fraction(),
        meter(9, "reach", "Reach").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/cone.js", "text/javascript", include_str!("../ui/cone.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            guard_start: (0.0, 0),
            levels: LevelPair::new(EASE_MS, rate, 0),
            ride_mid: Smooth::new(0.0, EASE_MS, rate),
            throw: Smooth::new(0.0, EASE_MS, rate),
            matcher: Match::new(rate),
            follow: Follow::new(rate),
            halves: MidSide::new(rate),
            rendering: false,
            soon: false,
            played: false,
            cone: Cone::new(rate),
            sides: Oversampled::new(rate, false, Rider::new(rate)),
            middle: Oversampled::new(rate, false, Rider::new(rate)),
            side_rings: vec![0.0; 2 * ring_of(rate)],
            mid_rings: vec![0.0; 2 * ring_of(rate)],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            paces: [Pace::new(rate); 2],
            reach: 0.0,
            reach_fall: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        (self.sides.delay() + rest_of(self.rate) + self.bands.delay() + self.halves.delay()) as u32
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
        // Rendering at its best, the guard for bass on the sides is
        // done with no turn of phase, which costs latency: so it is
        // decided here, from the settings the render starts with.
        let choice = |i: usize| Self::PARAMS[i].plain(settings[i]).round() as usize;
        let best = quality(choice(OVERSAMPLING), choice(RENDER), self.rendering)
            .as_rendered(self.played)
            .best;
        self.guard_start = match best {
            true => (
                kit::sides_corner(at(GUARD), at(SIDES_HIGHER)),
                choice(SLOPE),
            ),
            false => (0.0, 0),
        };
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        let played = (Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5) as u32;
        4 * (BandMix::read(at, MIX, BANDS).latency_ms()) + 2 * played + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.ride_mid = Smooth::new(0.0, EASE_MS, rate);
        self.throw = Smooth::new(at(THROW) * 0.01 / SOUND, EASE_MS, rate);
        self.matcher = Match::new(rate);
        self.follow = Follow::new(rate);
        self.halves = MidSide::new(rate);
        let (guard, slope) = self.guard_start;
        self.halves.straighten(guard, slope);
        self.cone = Cone::new(rate);
        self.sides = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Rider::new(rate),
        );
        self.middle = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Rider::new(rate),
        );
        self.side_rings = vec![0.0; 2 * ring_of(rate)];
        self.mid_rings = vec![0.0; 2 * ring_of(rate)];
        let late = self.sides.delay() + rest_of(rate) + 1;
        self.waiting = std::array::from_fn(|_| Delay::new(late));
        self.paces = [Pace::new(rate); 2];
        self.reach = 0.0;
        self.reach_fall = 1.0 / (REACH_HOLD_MS * 0.001 * rate);
        self.levels = LevelPair::new(EASE_MS, rate, self.latency() as usize);
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.bands.reset();
        self.follow.reset();
        self.halves.reset();
        self.cone.reset();
        self.sides.reset(|_| ());
        self.middle.reset(|_| ());
        self.side_rings.fill(0.0);
        self.mid_rings.fill(0.0);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.paces.iter_mut().for_each(Pace::reset);
        self.reach = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        // The throw in seconds of sound: how much nearer the cone
        // brings what rides it at the end of its travel.
        let throw = block.value(THROW) * 0.01 / SOUND;
        let push = db_to_gain(block.value(PUSH));
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let gain_in = block.value(GAIN_IN);
        let output = block.value(OUTPUT);
        let ride_mid = match block.choice(RIDES) {
            BOTH => 1.0,
            _ => 0.0,
        };
        let matching = block.choice(MATCH) == 1;
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        // The guard for bass on the sides is set and left: once a block.
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        let keyed = block.on(KEY);
        // What pushes the cone is set and left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let hearing = block.on(KEY_HEAR);
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        // The cone is a filter on what pushes it, never on the sound,
        // so it is set once a block and a step in it is not heard.
        self.cone
            .set(block.value(CONE), q_of(block.value(DAMPING) / 100.0));
        let rest = rest_of(self.rate);
        let late = (self.sides.delay() + rest + 1) as f32;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut at = 0.0f32;
        for i in 0..block.frames() {
            // What came in, before Input: matching holds the level
            // going out to this, so Input then only pushes the cone.
            let came = self.matcher.came(0, sample(block, 0, i))
                + self.matcher.came(1, sample(block, 1, i));
            let (gain_in, output) = self.levels.next(gain_in, output);
            let throw = self.throw.next(throw);
            let ride_mid = self.ride_mid.next(ride_mid);
            // Input is the level of everything that follows: what
            // pushes, what rides, and what it is mixed with.
            let (left, right) = (sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in);
            let (mid, side) = kit_dsp::encode(left, right);
            // What fills the cone: the middle, or with the sidechain on
            // the middle of the track routed there, and then nothing
            // of this sound's own.
            // Of either it can be the sides in place of the middle,
            // and only between two pitches.
            let heard = match keyed {
                true => self.follow.next(
                    key_sample(block, 0, i) * gain_in,
                    key_sample(block, 1, i) * gain_in,
                ),
                false => self.follow.next(left, right),
            };
            block.follow(i, heard.raw);
            at = self.cone.next(heard.one, push);
            self.reach = (self.reach - self.reach_fall).max(at.abs());
            let ahead = at * throw;

            // Each half at the rate that keeps its bend from folding
            // back: Auto asks only of a half that rides and is moving.
            let mid_ahead = ahead * ride_mid;
            let [side_rate, mid_rate] = match quality.rate {
                Rate::Fixed(log2) => [log2, log2],
                Rate::Auto => [
                    self.paces[0].next(side, ahead),
                    self.paces[1].next(mid, mid_ahead),
                ],
            };
            let rings = &mut self.side_rings;
            let ridden_side = self.sides.next(side, ahead, side_rate, |rider, x, ahead| {
                rider.next(rings, x, ahead)
            });
            let rings = &mut self.mid_rings;
            let ridden_mid = self
                .middle
                .next(mid, mid_ahead, mid_rate, |rider, x, ahead| {
                    rider.next(rings, x, ahead)
                });

            // Both come out late, so what they are mixed with waits.
            let [left_was, right_was] = &mut self.waiting;
            left_was.write(left);
            right_was.write(right);
            let (left, right) = (left_was.read(late), right_was.read(late));
            let (mid, side) = kit_dsp::encode(left, right);
            // The middle rides only as far as Rides has eased it in;
            // still, it is the middle as it was, only late.
            let ridden_mid = mid + (ridden_mid - mid) * ride_mid;
            // The Mix, plain or by band. By band it is late by what the
            // bands need, and what the level is matched to waits as
            // long.
            let mid = self.bands.next(0, mid, ridden_mid);
            let side = self.bands.next(1, side, ridden_side);
            let came = self.bands.wait(0, came);

            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            let (out_l, out_r) = kit_dsp::decode(mid, side);
            let made = self.matcher.made(0, out_l) + self.matcher.made(1, out_r);
            let output = output * self.matcher.next(came, made, matching);
            // Soloing and weighing the halves come last.
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (out_l, out_r) = kit_dsp::decode(mid, side);
            let outs = [out_l * output, out_r * output];
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [heard.left, heard.right],
                false => outs,
            };
            for (ch, value) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(TRAVEL, ((at + 1.0) * 0.5) as f64);
        block.meter(REACH, self.reach.min(1.0) as f64);
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block.key(ch).map_or(0.0, |buf| buf[i])
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(ConeRider);
kit_clap::export!(ConeRider);
