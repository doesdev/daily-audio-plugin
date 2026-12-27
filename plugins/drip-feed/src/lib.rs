//! Drip Feed: an instrument whose every key is a dripping tap. Each
//! held key runs Shaw's faucet (`faucet`), a hanging drop on a spring
//! that water runs into, and each drop that falls sounds the key as a
//! bubble's ping. With plenty of water the drops fall evenly; with
//! less, the water left swinging at the tap decides when the next one
//! goes, and they fall long, short, short, then broken, then in fives,
//! then dotted pairs, and never the same twice. The faucet is slowed
//! or hurried so that its drops come at the Rate on average.
//!
//! What drops need not be water. Given a sound, each drop rings as the
//! sound does, or is a slice of it (`cast`).

mod cast;
pub mod faucet;

use cast::{Cast, LOT, Mine, Way};
pub use cast::{place_of, reach_of};
use faucet::{Faucet, STEP};
use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Built, Carries, Info, Param, Parts, Plugin, Role, Side};
use kit::{list, meter, range};
use kit_dsp::Smooth;
use kit_sound::{Sound, Sounds};
use std::f64::consts::{FRAC_PI_4, TAU};

// Indexes into PARAMS, for `Block`.
pub const UNREST: usize = 0;
pub const RATE: usize = 1;
pub const APART: usize = 2;
pub const TOUCH: usize = 3;
pub const RING: usize = 4;
pub const RISE: usize = 5;
pub const GIVE: usize = 6;
pub const SPLASH: usize = 7;
pub const WIDTH: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const VOICE: usize = 11;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const SWELL: usize = 1;
pub const DRIP: usize = 2;

// The Rate's choices, and how many quarter notes each is.
pub const QUARTER: usize = 0;
pub const EIGHTH: usize = 1;
pub const SIXTEENTH: usize = 3;
pub const RATES: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];

// What the drops are made of.
pub const WATER: usize = 0;
pub const RUNG: usize = 1;
pub const SLICED: usize = 2;

/// How many keys drip at once.
pub const TAPS: usize = 16;
/// How many drops of one key can ring at once.
const PINGS: usize = 4;
/// What the sum of the drops is brought to.
const HEARD: f64 = 0.3;
const EASE_MS: f32 = 20.0;
/// How long a drop takes to come in, so that it does not click.
const FADE_IN_S: f64 = 0.0005;
/// How long the splash of a drop lasts, its time to fall by e.
const SPLASH_S: f64 = 0.0012;
/// How long what is cut off takes to fall by e, so that a drop whose
/// place is taken, or whose sound is taken out, does not click.
const CUT_S: f64 = 0.001;

/// How far a key sits from the middle, -1 to 1 across four octaves
/// either side of the F# above middle C.
pub fn seat(key: u8) -> f64 {
    ((key as f64 - 66.0) / 30.0).clamp(-1.0, 1.0)
}

/// Each key's own lean on its pace, -1 to 1: the golden ratio's turns
/// so that no two near keys lean alike.
pub fn lean(key: u8) -> f64 {
    ((key as f64 * 0.618_033_988_75).fract() - 0.5) * 2.0
}

/// How much more unrest a key is played with at Touch, for its
/// velocity of 0 to 1: a quarter either way at the most.
pub fn touched(unrest: f64, touch: f64, velocity: f64) -> f64 {
    (unrest + touch * (velocity - 0.5) * 0.5).clamp(0.0, 1.0)
}

// A drop as it rings: a phasor turned each sample by a turn that is
// itself nudged round as the pitch climbs, so that nothing is worked
// out by a sine while it rings.
#[derive(Clone, Copy, Default)]
struct Ping {
    on: bool,
    // Where the phasor stands, and the turn it takes a sample.
    re: f64,
    im: f64,
    turn_re: f64,
    turn_im: f64,
    // The turn as an angle, at the drop's own pitch and as it climbs.
    angle: f64,
    base: f64,
    bend: f64,
    loud: f64,
    // Each falls from one: the ring, the rise still to come, the
    // splash. The fade in rises to one.
    ring: f64,
    rise: f64,
    splash: f64,
    fade: f64,
}

#[derive(Clone, Copy)]
struct Shape<'a> {
    unrest: f64,
    touch: f64,
    apart: f64,
    // Model time a sample, at no lean and at the mean of no unrest.
    beat_s: f64,
    ring_fall: f64,
    rise_fall: f64,
    splash_fall: f64,
    // The Rise as a power of e, for the climb's ratio.
    rise: f64,
    give: f64,
    splash: f64,
    width: f64,
    // What the drops are made of, with the sound there is.
    voice: usize,
    mine: Option<&'a Mine>,
    way: Way,
    cut_fall: f64,
}

#[derive(Clone, Copy)]
struct Tap {
    key: u8,
    down: bool,
    pedalled: bool,
    velocity: f64,
    faucet: Faucet,
    // Steps of the faucet owed, carried from sample to sample.
    owed: f64,
    pings: [Ping; PINGS],
    casts: [Cast; PINGS],
    // What is left of those that were cut off.
    cut: f64,
    // The casts are worked out a lot at a time: that lot, how far into
    // it the tap is, and whether there are any.
    lot: [f64; LOT],
    at: usize,
    casting: bool,
    noise: u32,
    last_noise: f64,
    // Drops let go since the tap was struck.
    falls: u32,
}

impl Tap {
    fn new() -> Self {
        Self {
            key: 0,
            down: false,
            pedalled: false,
            velocity: 0.0,
            faucet: Faucet::new(),
            owed: 0.0,
            pings: [Ping::default(); PINGS],
            casts: [Cast::NONE; PINGS],
            cut: 0.0,
            lot: [0.0; LOT],
            at: 0,
            casting: false,
            noise: 1,
            last_noise: 0.0,
            falls: 0,
        }
    }

    fn dripping(&self) -> bool {
        self.down || self.pedalled
    }

    fn sounding(&self) -> bool {
        self.dripping() || self.casting || self.pings.iter().any(|p| p.on)
    }

    fn loud(&self) -> f64 {
        let water = self.pings.iter().map(|p| p.loud * p.ring);
        let casts = self.casts.iter().filter(|c| c.on).map(|c| c.loud * c.ring);
        water.sum::<f64>() + casts.sum::<f64>()
    }

    // The sound the drops are made of has changed.
    fn parted(&mut self) {
        self.cut += self.casts.iter_mut().map(Cast::parted).sum::<f64>();
    }

    fn unrest(&self, s: &Shape) -> f64 {
        touched(s.unrest, s.touch, self.velocity)
    }

    fn strike(&mut self, key: u8, velocity: u8, s: &Shape, rate: f64) {
        self.key = key;
        self.down = true;
        self.pedalled = false;
        self.velocity = velocity as f64 / 127.0;
        // The tap starts within its pattern, just as a drop falls.
        let at = faucet::nearest(self.unrest(s));
        self.faucet = at.faucet;
        self.owed = 0.0;
        self.noise = 0x9E37_79B9 ^ key as u32;
        let q = faucet::flow(self.unrest(s));
        self.drop(at.fell, q, s, rate);
    }

    // A drop of `fell` sounds the key, lower the bigger it is.
    fn drop(&mut self, fell: f64, q: f64, s: &Shape, rate: f64) {
        let typical = q * faucet::mean_interval(self.unrest(s));
        let size = (fell / typical).max(1e-3);
        let hz = 440.0
            * 2f64.powf((self.key as f64 - 69.0) / 12.0)
            * 2f64.powf(-s.give * size.log2() / 1200.0);
        self.falls = self.falls.wrapping_add(1);
        let loud = self.velocity * size.sqrt().min(2.0);
        if let (RUNG | SLICED, Some(mine)) = (s.voice, s.mine) {
            let new = match s.voice {
                RUNG => Cast::rung(mine, &s.way, hz, loud),
                _ => Cast::sliced(mine, &s.way, hz, size, loud),
            };
            return self.cast(new, s);
        }
        if hz >= 0.45 * rate {
            return;
        }
        // The quietest ringing ping is let go for it.
        let slot = (0..PINGS)
            .min_by(|a, b| {
                let l = |p: &Ping| if p.on { p.loud * p.ring } else { -1.0 };
                l(&self.pings[*a]).total_cmp(&l(&self.pings[*b]))
            })
            .unwrap_or(0);
        let angle = TAU * hz / rate;
        self.pings[slot] = Ping {
            on: true,
            re: 1.0,
            im: 0.0,
            turn_re: angle.cos(),
            turn_im: angle.sin(),
            angle,
            base: angle,
            bend: 1.0,
            loud,
            ring: 1.0,
            rise: 1.0,
            splash: 1.0,
            fade: 0.0,
        };
    }

    // Lets a drop of a sound go, from this sample on. The quietest
    // there is gives its place up: it has had its part of this lot, and
    // what it ends on is let down from the next.
    fn cast(&mut self, mut new: Cast, s: &Shape) {
        if !self.casting {
            self.casting = true;
            self.at = 0;
            self.lot = [0.0; LOT];
        }
        let quiet = |c: &Cast| if c.on { c.loud * c.ring } else { -1.0 };
        new.add(&mut self.lot[self.at..], s.mine, &s.way);
        let slot = (self.casts.iter_mut()).min_by(|a, b| quiet(a).total_cmp(&quiet(b)));
        if let Some(slot) = slot {
            self.cut += slot.stopped();
            *slot = new;
        }
    }

    fn next_lot(&mut self, s: &Shape) {
        self.at = 0;
        self.lot = [0.0; LOT];
        for x in &mut self.lot {
            *x = self.cut;
            self.cut *= s.cut_fall;
        }
        if self.cut.abs() < 1e-6 {
            self.cut = 0.0;
        }
        for c in self.casts.iter_mut().filter(|c| c.on) {
            c.add(&mut self.lot, s.mine, &s.way);
        }
        self.casting = self.cut != 0.0 || self.casts.iter().any(|c| c.on);
    }

    fn noise(&mut self) -> f64 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let white = self.noise as f64 / u32::MAX as f64 * 2.0 - 1.0;
        // The difference keeps it high, where a splash is.
        let high = 0.5 * (white - self.last_noise);
        self.last_noise = white;
        high
    }

    fn sample(&mut self, s: &Shape, q: f64, steps: f64, rate: f64) -> f64 {
        if self.dripping() {
            self.owed += steps;
            while self.owed >= 1.0 {
                self.owed -= 1.0;
                if let Some(fell) = self.faucet.step(q, STEP) {
                    self.drop(fell, q, s, rate);
                }
            }
        }
        let fade_step = 1.0 / (FADE_IN_S * rate);
        let mut out = 0.0;
        let mut splashing = 0.0;
        for p in self.pings.iter_mut().filter(|p| p.on) {
            out += p.loud * p.ring * p.fade * p.im;
            splashing += p.loud * p.splash;
            if s.rise > 0.0 {
                // The climb's ratio, e to the Rise times the climb
                // done, moved on by the little the climb moves in a
                // sample, and the turn moved round by as little: each
                // by its series, which is exact to well under a
                // millionth of a cent at these sizes.
                let x = s.rise * p.rise * (1.0 - s.rise_fall);
                p.bend *= 1.0 + x * (1.0 + x * (0.5 + x / 6.0));
                let to = p.base * p.bend;
                let d = to - p.angle;
                p.angle = to;
                let (c, sn) = (1.0 - d * d * 0.5, d * (1.0 - d * d / 6.0));
                let (tr, ti) = (p.turn_re, p.turn_im);
                p.turn_re = tr * c - ti * sn;
                p.turn_im = ti * c + tr * sn;
                let keep = 1.5 - 0.5 * (p.turn_re * p.turn_re + p.turn_im * p.turn_im);
                p.turn_re *= keep;
                p.turn_im *= keep;
            }
            let (r, i) = (p.re, p.im);
            p.re = r * p.turn_re - i * p.turn_im;
            p.im = i * p.turn_re + r * p.turn_im;
            // Held to a length of one, so that it neither grows nor dies.
            let keep = 1.5 - 0.5 * (p.re * p.re + p.im * p.im);
            p.re *= keep;
            p.im *= keep;
            p.ring *= s.ring_fall;
            p.rise *= s.rise_fall;
            p.splash *= s.splash_fall;
            p.fade = (p.fade + fade_step).min(1.0);
            if p.ring < 1e-4 {
                p.on = false;
            }
        }
        if self.casting {
            out += self.lot[self.at];
            self.at += 1;
            if self.at == LOT {
                self.next_lot(s);
            }
        }
        if s.splash > 0.0 && splashing > 1e-5 {
            out += s.splash * splashing * 4.0 * self.noise();
        }
        out
    }
}

pub struct DripFeed {
    rate: f32,
    taps: Vec<Tap>,
    sustain: bool,
    // The tap struck last, which the picture shows.
    last: Option<usize>,
    output: Smooth,
    drip: f64,
    // A block as it is made: what is kept is read out of the block for
    // as long as one is, so it is not written to until it is done.
    made: [Vec<f32>; 2],
}

impl DripFeed {
    fn shape<'a>(&self, block: &'a Block) -> Shape<'a> {
        let rate = self.rate as f64;
        let share = |i: usize| block.value(i) as f64 / 100.0;
        let bpm = block
            .transport
            .tempo
            .unwrap_or(kit::round::OWN_TEMPO)
            .max(1.0);
        let ring_s = block.value(RING) as f64 / 1000.0;
        // The Ring is the time to fall 60 dB.
        let ring_fall = (-6.907_755 / (ring_s * rate)).exp();
        // The rise is most of the way there in a third of the Ring.
        let rise_fall = (-3.0 / (ring_s / 3.0 * rate)).exp();
        let rise = block.value(RISE) as f64 * std::f64::consts::LN_2 / 12.0;
        let splash = share(SPLASH);
        Shape {
            unrest: share(UNREST),
            touch: share(TOUCH),
            apart: share(APART),
            beat_s: RATES[block.choice(RATE).min(RATES.len() - 1)] * 60.0 / bpm,
            ring_fall,
            rise_fall,
            splash_fall: (-1.0 / (SPLASH_S * rate)).exp(),
            rise,
            give: block.value(GIVE) as f64,
            splash,
            width: share(WIDTH),
            voice: block.choice(VOICE),
            mine: block.kept::<Option<Mine>>().and_then(Option::as_ref),
            way: Way {
                rate,
                ring_s,
                ring_fall,
                ring_lot: ring_fall.powi(LOT as i32),
                rise_fall,
                rise_lot: rise_fall.powi(LOT as i32),
                rise,
                hit: 4.0 * splash,
                fade_step: 1.0 / (FADE_IN_S * rate),
            },
            cut_fall: (-1.0 / (CUT_S * rate)).exp(),
        }
    }

    fn hear(&mut self, data: [u8; 3], s: &Shape) {
        let (kind, key, value) = (data[0] & 0xF0, data[1] & 0x7F, data[2]);
        match (kind, value) {
            (0x90, v) if v > 0 => self.press(key, v, s),
            (0x80, _) | (0x90, _) => {
                let sustain = self.sustain;
                for t in self.taps.iter_mut().filter(|t| t.down && t.key == key) {
                    t.down = false;
                    t.pedalled = sustain;
                }
            }
            (0xB0, _) if key == 64 => {
                self.sustain = value >= 64;
                if !self.sustain {
                    self.taps.iter_mut().for_each(|t| t.pedalled = false);
                }
            }
            (0xB0, _) if key == 120 || key == 123 => {
                self.sustain = false;
                for t in self.taps.iter_mut() {
                    t.down = false;
                    t.pedalled = false;
                }
            }
            _ => {}
        }
    }

    fn press(&mut self, key: u8, velocity: u8, s: &Shape) {
        let taps = &self.taps;
        let quietest = |dripping: bool| {
            (0..taps.len())
                .filter(|i| taps[*i].dripping() == dripping)
                .min_by(|a, b| taps[*a].loud().total_cmp(&taps[*b].loud()))
        };
        let slot = (taps.iter().position(|t| t.dripping() && t.key == key))
            .or_else(|| taps.iter().position(|t| !t.sounding()))
            .or_else(|| quietest(false))
            .or_else(|| quietest(true));
        if let Some(slot) = slot {
            let rate = self.rate as f64;
            self.taps[slot].strike(key, velocity, s, rate);
            self.last = Some(slot);
            self.drip = 1.0;
        }
    }
}

impl Plugin for DripFeed {
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Drip Feed",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "An instrument whose every key is a dripping tap",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.drip-feed",
        vst3_processor: [0x2423_3626, 0x2D2E_EDE2, 0xAFF3_5346, 0x0529_1429],
        vst3_controller: [0x8807_E1EC, 0xB42F_6756, 0x889A_5334, 0x00C3_8105],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (900, 620),
        min_size: (675, 465),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        range(0, "unrest", "Unrest", "Faucet", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How little water runs: with plenty the drops fall evenly, with less they fall in threes, fives, dotted pairs or never alike"),
        list(1, "rate", "Rate", "Faucet", &["1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"], EIGHTH)
            .about("How often a drop falls on average, in notes of the song's tempo"),
        range(2, "apart", "Apart", "Faucet", (0.0, 10.0, 0.0), "%")
            .decimals(1)
            .about("How far each key's tap runs at a pace of its own, so a chord's drops drift apart"),
        range(3, "touch", "Touch", "Faucet", (0.0, 100.0, 30.0), "%")
            .decimals(0)
            .about("How much more unrest a harder key is played with, and less a softer one"),
        range(4, "ring", "Ring", "Drop", (5.0, 2000.0, 300.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long each drop rings, to 60 dB down"),
        range(5, "rise", "Rise", "Drop", (0.0, 12.0, 3.0), "st")
            .decimals(1)
            .about("How far each drop's pitch climbs as it rings, as a bubble's does when it rises"),
        range(6, "give", "Give", "Drop", (0.0, 200.0, 40.0), "cents")
            .decimals(0)
            .about("How much lower a bigger drop sounds, and higher a smaller one, for each doubling"),
        range(7, "splash", "Splash", "Drop", (0.0, 100.0, 15.0), "%")
            .decimals(0)
            .about("How much of a short hiss each drop lands with, over its note"),
        range(8, "width", "Width", "Drop", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How far the keys are spread across the field, low to the left and high to the right"),
        kit::output_level(9),
        kit::bypass(10),
        list(11, "voice", "Drops as", "Drop", &["Water", "Body", "Slices"], WATER)
            .about("What each drop is made of: water, or a sound you bring in, as a body that rings the way it does or as slices of it, later in it the bigger the drop"),
        // Ids 40 to 42 are the meters'.
    ];

    const METERS: &'static [Param] = &[
        meter(40, "level", "Out"),
        meter(41, "swell", "Swell").fraction(),
        meter(42, "drip", "Drip").fraction(),
    ];

    const CARRIES: Option<Carries> = Some(kit_sound::CARRIES);

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Sounds::new()))
    }

    fn build(parts: &Parts) -> Option<Built> {
        Some(Box::new(Sound::kept(parts).map(Mine::of)))
    }

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/faucet.js",
            "text/javascript",
            include_str!("../ui/faucet.js"),
        ),
    ];

    fn new() -> Self {
        faucet::ready();
        let mut me = Self {
            rate: 48_000.0,
            taps: Vec::new(),
            sustain: false,
            last: None,
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            drip: 0.0,
            made: Default::default(),
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn prepare(&mut self, rate: f32, max_block: usize) {
        self.rate = rate;
        self.taps = vec![Tap::new(); TAPS];
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.made = [vec![0.0; max_block], vec![0.0; max_block]];
        self.reset();
    }

    fn reset(&mut self) {
        self.taps.iter_mut().for_each(|t| *t = Tap::new());
        self.sustain = false;
        self.last = None;
        self.drip = 0.0;
    }

    fn tail(&self) -> u32 {
        // The longest Ring, and a little more.
        (2.5 * self.rate) as u32
    }

    fn process(&mut self, block: &mut Block) {
        let s = self.shape(block);
        if block.kept_is_new() {
            self.taps.iter_mut().for_each(Tap::parted);
        }
        let rate = self.rate as f64;
        let output = db_to_gain(block.value(OUTPUT));
        let frames = block.frames();
        let mut loudest = 0.0f32;
        let mut next_event = 0;
        let falls = self.last.map(|i| self.taps[i].falls);
        // Each tap's flow, its steps a sample and its seat, worked out
        // again only where a key has come or gone.
        let mut ways = [(0.0f64, 0.0f64, 0.0f64, 0.0f64); TAPS];
        let mut moved = true;
        for i in 0..frames {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                self.hear(block.events[next_event].data, &s);
                next_event += 1;
                moved = true;
            }
            if moved {
                moved = false;
                for (way, t) in ways.iter_mut().zip(&self.taps) {
                    let u = t.unrest(&s);
                    let pace = 1.0 + s.apart * lean(t.key);
                    // Steps of the faucet a sample, so that a drop
                    // falls every Rate on average.
                    let steps = faucet::mean_interval(u) * pace / (s.beat_s * rate * STEP);
                    let angle = (s.width * seat(t.key) + 1.0) * FRAC_PI_4;
                    *way = (faucet::flow(u), steps, angle.cos(), angle.sin());
                }
            }
            let trim = self.output.next(output) as f64 * HEARD;
            let (mut l, mut r) = (0.0, 0.0);
            for (t, &(q, steps, left, right)) in self.taps.iter_mut().zip(&ways) {
                if t.sounding() {
                    let x = t.sample(&s, q, steps, rate) * trim;
                    l += x * left;
                    r += x * right;
                }
            }
            let (l, r) = (l as f32, r as f32);
            loudest = loudest.max(l.abs()).max(r.abs());
            self.made[0][i] = l;
            self.made[1][i] = r;
        }
        while next_event < block.events.len() {
            self.hear(block.events[next_event].data, &s);
            next_event += 1;
        }
        for (ch, made) in self.made.iter().enumerate().take(block.outputs()) {
            block.output(ch).copy_from_slice(&made[..frames]);
        }
        // The drip shown is lit by a drop of the key struck last and
        // falls away over a fifth of a second.
        self.drip *= (-(frames as f64) / (0.2 * rate)).exp();
        if let Some(last) = self.last
            && falls != Some(self.taps[last].falls)
        {
            self.drip = 1.0;
        }
        let swell = self.last.map_or(0.0, |i| {
            let t = &self.taps[i];
            if t.dripping() { t.faucet.swell() } else { 0.0 }
        });
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(SWELL, swell);
        block.meter(DRIP, self.drip);
    }
}

kit_vst3::export!(DripFeed);
kit_clap::export!(DripFeed);
