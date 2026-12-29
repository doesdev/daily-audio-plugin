//! Wound Bells: every key is a coil and a capacitor, struck, and every
//! key is wound on one core. A coil's core fills as it rings, and the
//! fuller the core the harder it is to magnetise, so the lower its
//! inductance and the higher every coil on it rings. A note struck
//! hard starts sharp and settles onto its pitch as it dies; a loud
//! note pulls every other note on the core up with it for as long as
//! it is loud. Share says how much of one core the keys are on.
//!
//! The coils are the kit's (`kit_dsp::Inductor`, `docs/tone.md`), the
//! same coil Yoke and Henry make their bands of, here rung by a strike
//! and heard alone. They bend, so the whole bank runs through the
//! kit's oversampler.
//!
//! A key can strike a sound someone brought in instead (`own`): its
//! coil fills the core as ever, and the sound's overtones ride on it.

mod own;

use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Built, Carries, Info, Param, Parts, Plugin, Rate, Role, Side};
use kit::{list, meter, quality, range, toggle};
use kit_dsp::{
    Bend, COIL_FLOOR, CoilBand, CoilKind, CoilShape, Filters, Inductor, Need, Oversampled, Ringing,
    Smooth, coil_fill, coil_push,
};
use kit_sound::{Sound, Sounds};
pub use own::{Own, RIDERS, Rider};

// Indexes into PARAMS, for `Block`.
pub const BODY: usize = 0;
pub const RING: usize = 1;
pub const MALLET: usize = 2;
pub const SHARE: usize = 3;
pub const RELEASE: usize = 4;
pub const DRIVE: usize = 5;
pub const SIZE: usize = 6;
pub const IRON: usize = 7;
pub const OUTPUT: usize = 8;
pub const BYPASS: usize = 9;
pub const OVERSAMPLING: usize = 10;
pub const RENDER: usize = 11;
pub const PLAYED: usize = 12;
pub const FILTERS: usize = 13;
pub const OWN: usize = 14;
// Indexes into METERS: the level, how full the core is, then each
// voice's bend off its key, how loud it rings, how many coils are
// ringing, and each voice's key.
pub const LEVEL: usize = 0;
pub const CORE: usize = 1;
pub const BENDS: usize = 2;
pub const RINGS: usize = BENDS + VOICES;
/// How many coils are ringing, of all there are.
pub const COILS: usize = RINGS + VOICES;
pub const KEYS_AT: usize = COILS + 1;

/// How many notes ring at once.
pub const VOICES: usize = 8;
/// How many coils each note is: its partials.
pub const PARTIALS: usize = 3;

/// The bodies a key can be, by Body's index.
pub const BAR: usize = 0;
pub const BELL: usize = 1;
pub const DRUM: usize = 2;
pub const PLAIN: usize = 3;

/// Each body's partials, as multiples of the key's pitch, and how much
/// of a strike each takes: a free bar, a bell's prime, tierce and
/// nominal, a drum's first three modes, and the key alone. A partial
/// at nought is not wound at all.
pub const BODIES: [([f32; PARTIALS], [f32; PARTIALS]); 4] = [
    ([1.0, 2.756, 5.404], [1.0, 0.5, 0.3]),
    ([1.0, 1.19, 2.0], [1.0, 0.45, 0.6]),
    ([1.0, 1.594, 2.136], [1.0, 0.6, 0.45]),
    ([1.0, 1.0, 1.0], [1.0, 0.0, 0.0]),
];

/// The keys that sound: a piano's 88, A0 to C8. Struck bars and bells
/// stop about there, and a coil struck far over it would ask for a
/// rate no note in the range needs.
pub const LOWEST_KEY: u8 = 21;
pub const HIGHEST_KEY: u8 = 108;

/// The bend meters' span either way, in cents: a fraction of a half
/// is a note on its key, one an octave sharp, nought an octave flat.
pub const BEND_SPAN: f32 = 1200.0;
/// The key meters' span: a fraction is a key over 128.
pub const KEYS: f32 = 128.0;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the core's meter takes to fall back, in seconds.
const FILL_FALLS: f32 = 0.3;
// The coils are the kit's bell bands rung with nothing going through:
// what a band adds is its lift times the current in the coil, and the
// lift is read back out so what is heard is the current itself.
const LIFT_DB: f32 = 12.0;
// How loud a coil swinging at its full strike is heard: low enough
// that eight hard notes at once stay under full scale.
pub const HEARD: f32 = 0.15;
// How far a key's coil swings at full velocity, on the coil's own
// scale: one is where its core starts to give way at a full push.
pub const STRIKE: f64 = 0.5;
// How fast what a coil is heard at follows how full its core is, in
// seconds: slow beside a swing, so the ring is not bent by it, and
// fast beside a note.
const EVEN_S: f64 = 0.003;
// How fast what one coil fills the core with for the others follows
// how hard it swings, in seconds: slow beside a low note's swing, so
// no note is filled at twice another's pitch and pumped, and quick
// beside a strike, so a pull is heard as the note lands.
const SWUNG_S: f64 = 0.04;
// How fast what rides on a key's coil goes where the core takes the
// coil, in seconds: slow beside a low note's swing, which fills the
// core twice a turn, and quick beside a strike. And how often it is
// turned there, in times a second.
const RIDES_S: f64 = 0.01;
const TURNS: f32 = 3000.0;
// The longest anything rings, in seconds: as long as Ring goes, which
// is what the tail a host is told is worked out from.
const LONGEST_S: f32 = 10.0;
// How long a partial rings against its key: the higher, the shorter,
// as a struck body's partials do, by the root of how much higher.
const UPPER_RINGS: f32 = 0.5;
// The most a long mallet's strike is made up for on a high key, where
// a long touch takes less of the key's own pitch: four times, after
// which a long mallet on a high key is soft, as it is on a real one.
const MOST_MADE_UP: f64 = 4.0;
// Below this a released voice is silent and free.
const QUIET: f32 = 1e-5;
// Partials over this share of the host's rate are not wound.
const HIGHEST: f32 = 0.4;

// An upper partial lately heard under this, as a square on the
// coil's own scale, is under hearing: some 115 dB under a full strike.
const SPENT: f32 = 1e-12;

// How much of the way to where it is going a value eased over
// `seconds` goes each sample.
fn eased(seconds: f64, rate: f64) -> f32 {
    (1.0 - (-1.0 / (seconds * rate)).exp()) as f32
}

// How much higher a coil rings with its core `full`: all the way full,
// its inductance is at its least.
fn bent_by(full: f32) -> f32 {
    (1.0 + (1.0 / COIL_FLOOR - 1.0) * full).sqrt()
}

/// The pitch a key rings at, quietly.
pub fn hz_of(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}

/// How hard a half sine of `width` seconds strikes a coil ringing at
/// `hz`, against how hard it strikes one far under: its spectrum there
/// over its area.
pub fn mallet_reaches(hz: f64, width: f64) -> f64 {
    let turn = 2.0 * std::f64::consts::PI * hz * width / std::f64::consts::PI;
    let under = 1.0 - turn * turn;
    match under.abs() < 1e-3 {
        true => std::f64::consts::FRAC_PI_4,
        false => ((std::f64::consts::FRAC_PI_2 * turn).cos() / under).abs(),
    }
}

/// Every key's coils on the one core, run at whatever rate the bend
/// needs. Each voice is struck by a half sine it makes itself, so a
/// strike lands whole at any rate.
#[derive(Clone, Copy)]
struct Bank {
    rate: f64,
    coils: [Inductor; VOICES * PARTIALS],
    // Which coils are wound, and with what of a strike each takes and
    // how its current is read back from what it adds.
    wound: [bool; VOICES * PARTIALS],
    takes: [f32; VOICES * PARTIALS],
    lifts: [f32; VOICES * PARTIALS],
    // How loud each voice's own coil is heard: a body's is whole, and a
    // sound's is as loud as the note was in it.
    note: [f32; VOICES],
    // What rides on it, how full its core has been to them, and how
    // many samples until they are turned again.
    riding: [Ringing; VOICES],
    rides: [f32; VOICES],
    until: [u32; VOICES],
    // How full each coil's core has lately been, eased.
    filled: [f32; VOICES * PARTIALS],
    // How hard each coil has lately swung its flux, as its square
    // eased: what it fills the core with for the others.
    swung: [f32; VOICES * PARTIALS],
    // How loud each coil has lately been heard, as a square, eased.
    heard: [f32; VOICES * PARTIALS],
    // Upper partials that have rung down under hearing and are no
    // longer worked out, until the key is struck again.
    spent: [bool; VOICES * PARTIALS],
    // Whether every partial is worked out to the end of its ring, as a
    // render at Best has it.
    whole: bool,
    // How much of the way `filled` and `swung` go each sample.
    even: f32,
    ease: f32,
    ride: f32,
    share: f32,
    // Each voice's strike: how much of it is left, how long it is and
    // how tall, in seconds and on the coil's own scale.
    left: [f64; VOICES],
    width: [f64; VOICES],
    tall: [f64; VOICES],
    // Each voice's key's own coil, read for its pitch: where it last
    // stood, the time since it last rose through nought, and the last
    // swing it took, in seconds.
    last: [f32; VOICES],
    since: [f64; VOICES],
    period: [f64; VOICES],
    // How loud each voice has rung since last asked.
    rung: [f32; VOICES],
    fullest: f32,
}

impl Bank {
    fn new(rate: f32) -> Self {
        Self {
            rate: rate as f64,
            coils: [Inductor::new(rate); VOICES * PARTIALS],
            wound: [false; VOICES * PARTIALS],
            takes: [0.0; VOICES * PARTIALS],
            lifts: [1.0; VOICES * PARTIALS],
            note: [1.0; VOICES],
            riding: [Ringing::NONE; VOICES],
            rides: [0.0; VOICES],
            until: [0; VOICES],
            filled: [0.0; VOICES * PARTIALS],
            swung: [0.0; VOICES * PARTIALS],
            spent: [false; VOICES * PARTIALS],
            heard: [0.0; VOICES * PARTIALS],
            whole: false,
            even: eased(EVEN_S, rate as f64),
            ease: eased(SWUNG_S, rate as f64),
            ride: eased(RIDES_S, rate as f64),
            share: 1.0,
            left: [0.0; VOICES],
            width: [1e-3; VOICES],
            tall: [0.0; VOICES],
            last: [0.0; VOICES],
            since: [0.0; VOICES],
            period: [0.0; VOICES],
            rung: [0.0; VOICES],
            fullest: 0.0,
        }
    }

    fn reset(&mut self) {
        self.coils.iter_mut().for_each(Inductor::reset);
        self.riding.iter_mut().for_each(Ringing::reset);
        self.rides = [0.0; VOICES];
        self.filled = [0.0; VOICES * PARTIALS];
        self.swung = [0.0; VOICES * PARTIALS];
        self.spent = [false; VOICES * PARTIALS];
        self.heard = [0.0; VOICES * PARTIALS];
        self.left = [0.0; VOICES];
        self.last = [0.0; VOICES];
        self.since = [0.0; VOICES];
        self.period = [0.0; VOICES];
        self.rung = [0.0; VOICES];
        self.fullest = 0.0;
    }

    // A voice falls silent: its coils are emptied and unwound.
    fn quiet(&mut self, voice: usize) {
        for c in voice * PARTIALS..(voice + 1) * PARTIALS {
            self.coils[c].reset();
            self.wound[c] = false;
            self.filled[c] = 0.0;
            self.swung[c] = 0.0;
            self.spent[c] = false;
            self.heard[c] = 0.0;
        }
        self.riding[voice] = Ringing::NONE;
        (self.rides[voice], self.until[voice]) = (0.0, 0);
        (self.left[voice], self.last[voice]) = (0.0, 0.0);
        (self.since[voice], self.period[voice]) = (0.0, 0.0);
    }

    fn strike(&mut self, voice: usize, tall: f64, width: f64) {
        self.spent[voice * PARTIALS..][..PARTIALS].fill(false);
        self.left[voice] = width;
        self.width[voice] = width;
        self.tall[voice] = tall;
    }

    // What rides on voice `v`'s coil, one sample on: bent as far as the
    // core has lately bent the coil.
    #[inline]
    fn ridden(&mut self, v: usize) -> f32 {
        self.rides[v] += self.ride * (self.filled[v * PARTIALS] - self.rides[v]);
        if !self.riding[v].is_live() {
            return 0.0;
        }
        if self.until[v] == 0 {
            let rate = self.rate as f32;
            self.until[v] = (rate / TURNS).max(1.0) as u32;
            self.riding[v].settle(self.whole);
            self.riding[v].turn(bent_by(self.rides[v]), rate);
        }
        self.until[v] -= 1;
        self.riding[v].ring()
    }

    #[inline]
    fn next(&mut self) -> f32 {
        let dt = 1.0 / self.rate;
        let (even, ease) = (self.even, self.ease);
        let mut swung = [0.0f32; VOICES];
        let mut all = 0.0f32;
        for (c, coil) in self.coils.iter().enumerate() {
            if self.wound[c] && !self.spent[c] {
                let f = coil.felt();
                self.swung[c] += ease * (f * f - self.swung[c]);
                swung[c / PARTIALS] += self.swung[c];
                all += self.swung[c];
            }
        }
        let mut out = 0.0f32;
        let mut fullest = self.fullest;
        for (v, &swung_v) in swung.iter().enumerate() {
            let first = v * PARTIALS;
            if !self.wound[first] {
                continue;
            }
            let x = match self.left[v] > 0.0 {
                true => {
                    let gone = self.width[v] - self.left[v];
                    self.left[v] -= dt;
                    self.tall[v] * (std::f64::consts::PI * gone / self.width[v]).sin()
                }
                false => 0.0,
            } as f32;
            // The others on the core: this note's own other coils
            // whole, and the other notes' by Share, each by how hard
            // it has lately swung. A swing's square is half its
            // height's, so twice it is the height again.
            let others = self.share * (all - swung_v);
            let mut voice = 0.0f32;
            for c in first..first + PARTIALS {
                if !self.wound[c] || self.spent[c] {
                    continue;
                }
                let coil = &mut self.coils[c];
                let own = swung_v - self.swung[c];
                let around = (2.0 * (own + others).max(0.0)).sqrt();
                let into = x * self.takes[c];
                let current = (coil.next_among(into, around) - into) / self.lifts[c];
                fullest = fullest.max(coil.full());
                // A fuller core is easier to swing the current through,
                // so the same ring carries more of it: heard as the
                // ring's energy, which a fuller core does not add to,
                // a bent note is no louder for being bent.
                self.filled[c] += even * (coil.full() - self.filled[c]);
                let easier = 1.0 + (1.0 / COIL_FLOOR - 1.0) * self.filled[c];
                if c == first {
                    self.since[v] += dt;
                    let was = self.last[v];
                    if was <= 0.0 && current > 0.0 {
                        let after = current as f64 / (current - was) as f64;
                        let period = self.since[v] - after * dt;
                        self.period[v] = period;
                        self.since[v] = after * dt;
                    }
                    self.last[v] = current;
                }
                let heard = current / easier.sqrt();
                // An upper partial rung down under hearing, with the
                // strike over, is let go: the key's own coil is let go
                // with the note.
                self.heard[c] += ease * (heard * heard - self.heard[c]);
                if !self.whole && c != first && self.left[v] <= 0.0 && self.heard[c] < SPENT {
                    self.spent[c] = true;
                    self.coils[c].reset();
                    (self.swung[c], self.heard[c]) = (0.0, 0.0);
                }
                voice += match c == first {
                    true => heard * self.note[v],
                    false => heard,
                };
            }
            voice += self.ridden(v);
            self.rung[v] = self.rung[v].max(voice.abs());
            out += voice;
        }
        self.fullest = fullest;
        out
    }
}

impl Bend for Bank {
    // Each coil is set again for the new rate; the strike is in
    // seconds and the pitch reading too, so both carry on.
    fn retune(&mut self, rate: f32) {
        self.rate = rate as f64;
        self.even = eased(EVEN_S, self.rate);
        self.ease = eased(SWUNG_S, self.rate);
        self.ride = eased(RIDES_S, self.rate);
        self.coils.iter_mut().for_each(|c| c.retune(rate));
        self.riding.iter_mut().for_each(|r| r.turn_again(rate));
    }
}

/// One key held, or ringing on after it was let go.
#[derive(Clone, Copy, Default)]
struct Voice {
    key: u8,
    sounding: bool,
    released: bool,
    pedalled: bool,
    level: f32,
    // The sound it was struck of, if it was not a body: it rings on as
    // that whatever is brought in or taken out since.
    own: Option<Own>,
}

// What a voice's coils and riders were last wound by.
#[derive(Clone, Copy, PartialEq)]
struct Winding {
    key: u8,
    body: usize,
    ring: f32,
    // The longest anything in it may ring.
    most: f32,
    coil: CoilShape,
    share: f32,
}

/// The settings a strike and a block read, in their working terms.
#[derive(Clone, Copy)]
struct Settings {
    body: usize,
    // The sound a key strikes in place of the body.
    own: Option<Own>,
    ring: f32,
    mallet: f64,
    release: f32,
    coil: CoilShape,
    share: f32,
}

pub struct WoundBells {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Where When rendering and When playing stood when the plugin was
    // last started: what the filters were made for.
    render: usize,
    played: usize,
    // On the heap: it is large, and is made on a stack that is the
    // host's.
    bank: Box<Oversampled<Bank>>,
    // The rate Auto runs at, and the settings it was worked out from.
    auto: usize,
    auto_for: Option<(usize, [u32; 4])>,
    voices: [Voice; VOICES],
    winds: [Option<Winding>; VOICES],
    sustain: bool,
    output: Smooth,
    full: f32,
}

impl WoundBells {
    fn settings(block: &Block) -> Settings {
        Settings {
            body: block.choice(BODY).min(BODIES.len() - 1),
            own: (block.kept::<Option<Own>>().copied().flatten()).filter(|_| block.on(OWN)),
            ring: block.value(RING),
            mallet: block.value(MALLET) as f64 * 1e-3,
            release: block.value(RELEASE),
            coil: CoilShape {
                drive: block.value(DRIVE) / 100.0,
                size: block.value(SIZE),
                iron: block.value(IRON) / 100.0,
            },
            share: block.value(SHARE) / 100.0,
        }
    }

    // Winds and tunes voice `v`'s coils from the settings as they stand.
    fn tune(&mut self, v: usize, s: &Settings) {
        let voice = &self.voices[v];
        let most = match voice.released {
            true => s.release,
            false => LONGEST_S,
        };
        // A sound's own coil is the key alone: the rest rides on it.
        let body = voice.own.map_or(s.body, |_| PLAIN);
        let winding = Winding {
            key: voice.key,
            body,
            ring: s.ring,
            most,
            coil: s.coil,
            share: s.share,
        };
        // This is asked every block, and most of them nothing has moved.
        if self.winds[v] == Some(winding) {
            return;
        }
        self.winds[v] = Some(winding);
        let key_hz = hz_of(voice.key);
        let (times, takes) = BODIES[body];
        let highest = HIGHEST * self.rate;
        let note = voice.own.map_or(Rider::BODY, |own| own.note);
        let amp = 10f32.powf(LIFT_DB / 40.0);
        let bands: [(bool, CoilBand, f32, f32); PARTIALS] = std::array::from_fn(|p| {
            let hz = key_hz * times[p];
            let wound = takes[p] > 0.0 && hz < highest;
            let ring = (s.ring * note.ring / times[p].powf(UPPER_RINGS)).min(most);
            // A ring falls 60 dB in `ring` seconds when the band's
            // damping is this.
            let k = 13.8 / (2.0 * std::f32::consts::PI * hz * ring);
            let band = CoilBand {
                kind: CoilKind::Bell,
                hz,
                gain_db: LIFT_DB,
                q: 1.0 / (k * amp),
            };
            // Each partial takes its share of the strike, made up for
            // how much faster it swings, so the body sets its colour.
            (wound, band, takes[p] / times[p], k * (amp * amp - 1.0))
        });
        let coil = s.coil;
        let share = s.share;
        let own = voice.own;
        self.bank.each(|bank| {
            bank.share = share;
            bank.note[v] = note.gain;
            if let Some(own) = &own {
                own.wind(&mut bank.riding[v], key_hz, highest, |r| {
                    (s.ring * r).min(most)
                });
                bank.until[v] = 0;
            }
            for (p, (wound, band, take, lift)) in bands.iter().enumerate() {
                let c = v * PARTIALS + p;
                if bank.wound[c] && !wound {
                    bank.coils[c].reset();
                }
                bank.wound[c] = *wound;
                bank.takes[c] = *take;
                bank.lifts[c] = *lift;
                bank.coils[c].set(band, &coil);
            }
        });
    }

    // The rate Auto runs at: what the hardest strike on any key would
    // want, from the settings alone. A note that is ringing is never
    // moved to another rate by what it or another note does, since a
    // coil that rings on its own would come out of the move a little
    // along its swing; only a setting moved does it.
    fn auto_rate(&mut self, s: &Settings) -> usize {
        let held = [s.coil.drive, s.coil.size, s.coil.iron, s.share].map(f32::to_bits);
        // What rides on a coil bends nothing, and wants no rate.
        let body = s.own.map_or(s.body, |_| PLAIN);
        if self.auto_for == Some((body, held)) {
            return self.auto;
        }
        let (times, takes) = BODIES[body];
        let highest = HIGHEST * self.rate;
        let mut log2 = 0;
        for key in LOWEST_KEY..=HIGHEST_KEY {
            for p in 0..PARTIALS {
                let hz = hz_of(key) * times[p];
                if takes[p] <= 0.0 || hz >= highest {
                    continue;
                }
                // Its own hardest swing, the others on the core around
                // it as hard, and the pitch a full core takes it to.
                let push = coil_push(&s.coil, hz as f64) as f32;
                let reach = STRIKE as f32 * push * (1.0 + s.share);
                let full = coil_fill(reach, s.coil.iron);
                let bent = hz * bent_by(full);
                log2 = log2.max(Need::wanted(self.rate, reach, bent.min(highest)));
            }
        }
        self.auto_for = Some((body, held));
        self.auto = log2;
        log2
    }

    fn hear(&mut self, data: [u8; 3], s: &Settings) {
        let (kind, key, value) = (data[0] & 0xF0, data[1], data[2]);
        match (kind, value) {
            (0x90, v) if v > 0 && (LOWEST_KEY..=HIGHEST_KEY).contains(&key) => {
                self.press(key, v, s)
            }
            (0x90, v) if v > 0 => {}
            (0x80, _) | (0x90, _) => self.lift(key, s),
            (0xB0, _) if key == 64 => {
                self.sustain = value >= 64;
                if !self.sustain {
                    for v in 0..VOICES {
                        if self.voices[v].pedalled {
                            self.voices[v].released = true;
                            self.voices[v].pedalled = false;
                            self.tune(v, s);
                        }
                    }
                }
            }
            (0xB0, _) if key == 120 || key == 123 => {
                self.sustain = false;
                for v in 0..VOICES {
                    if self.voices[v].sounding {
                        self.voices[v].released = true;
                        self.tune(v, s);
                    }
                }
            }
            _ => {}
        }
    }

    fn press(&mut self, key: u8, velocity: u8, s: &Settings) {
        let voices = &self.voices;
        let same = voices.iter().position(|v| v.sounding && v.key == key);
        let free = || voices.iter().position(|v| !v.sounding);
        let quietest = || {
            (0..VOICES)
                .min_by(|&a, &b| voices[a].level.total_cmp(&voices[b].level))
                .unwrap_or(0)
        };
        let v = same.or_else(free).unwrap_or_else(quietest);
        // A key struck again strikes its own coils again, ringing as
        // they are; a voice taken from another key, or struck
        // of something else, starts empty.
        let was = &self.voices[v];
        if was.key != key || !was.sounding || was.own != s.own {
            self.bank.each(|bank| bank.quiet(v));
            self.winds[v] = None;
        }
        let velocity = velocity as f32 / 127.0;
        self.voices[v] = Voice {
            key,
            sounding: true,
            released: false,
            pedalled: false,
            level: velocity,
            own: s.own,
        };
        self.tune(v, s);
        // The strike's height, for the key's coil to swing to the
        // velocity: a half sine's area is its height times two over pi
        // of its width, and a coil is swung by that area times how
        // fast it turns, less what a long mallet leaves of its pitch.
        let hz = hz_of(key) as f64;
        let width = s.mallet;
        let reaches = mallet_reaches(hz, width).max(1.0 / MOST_MADE_UP);
        let area = 2.0 / std::f64::consts::PI * width;
        let tall = STRIKE * velocity as f64 / (2.0 * std::f64::consts::PI * hz * area * reaches);
        // A sound's overtones are struck as hard as the coil comes to
        // swing: less than the velocity only where a long mallet was not
        // made up for whole.
        let made = mallet_reaches(hz, width) / reaches;
        let rides = STRIKE as f32 * velocity * made as f32;
        self.bank.each(|bank| {
            bank.strike(v, tall, width);
            own::strike(&mut bank.riding[v], rides, hz as f32, width as f32);
        });
    }

    // A key let go: its coils are damped from that sample, not the
    // next block's, so the size of a block is never heard.
    fn lift(&mut self, key: u8, s: &Settings) {
        for v in 0..VOICES {
            let voice = self.voices[v];
            if !voice.sounding || voice.key != key || voice.released {
                continue;
            }
            match self.sustain {
                true => self.voices[v].pedalled = true,
                false => {
                    self.voices[v].released = true;
                    self.tune(v, s);
                }
            }
        }
    }
}

impl Plugin for WoundBells {
    // Notes made by struck coils: struck and tuned, so a synth.
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Wound Bells",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Struck coils on one core, which bend each other's pitch",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.wound-bells",
        vst3_processor: [0x8505_5270, 0xB749_07E1, 0x3D38_9B38, 0x1121_4335],
        vst3_controller: [0xE75F_5A0E, 0x0E5B_B299, 0x18A5_F252, 0xF725_A05F],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (860, 600),
        min_size: (645, 450),
    };
    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        list(0, "body", "Body", "Strike", &["Bar", "Bell", "Drum", "Plain"], BAR)
            .about("What each key is: a bar, a bell or a drum, three coils at its partials, or one coil alone"),
        range(1, "ring", "Ring", "Strike", (0.2, 10.0, 4.0), "s")
            .skew(2.5)
            .step(0.01)
            .decimals(2)
            .about("How long a held note takes to fall 60 dB, played quietly. Its higher partials ring shorter"),
        range(2, "mallet", "Mallet", "Strike", (0.2, 10.0, 1.2), "ms")
            .skew(2.5)
            .step(0.1)
            .decimals(1)
            .about("How long the mallet stays on the key: short is hard and bright, long is soft and dark"),
        Param {
            default: 100.0,
            about: "How much of one core the keys are wound on. At nothing each note bends only itself; at all of it, a loud note pulls every ringing note up with it",
            ..kit::coil_share(3)
        },
        range(4, "release", "Release", "Strike", (0.05, 5.0, 0.5), "s")
            .skew(2.5)
            .step(0.01)
            .decimals(2)
            .about("How long a note takes to fall 60 dB once its key is let go"),
        Param {
            default: 25.0,
            about: "How hard a strike fills the core: the harder, the sharper a loud note starts and the further it pulls the others",
            ..kit::coil_drive(5)
        },
        // As large as a coil goes, so every bass note fills the core
        // alike and a low note pulls the others no more than eight
        // times as hard as one an octave over the size.
        Param {
            default: 1000.0,
            ..kit::coil_size(6)
        },
        // Nickel: it holds straight and then gives way, so a soft note
        // rings true and a hard one jumps.
        Param {
            default: 0.0,
            ..kit::coil_iron(7)
        },
        kit::output_level(8),
        kit::bypass(9),
        kit::oversampling(10),
        kit::render_quality(11),
        // 12 to 38 are the meters'.
        kit::play_best(39),
        kit::filters(40),
        toggle(41, "own", "Own", "Strike", false)
            .about("Strikes the sound you bring in, in place of the body: every overtone of it, as loud and as long as it was, bent by the core as a body is"),
    ];

    const METERS: &'static [Param] = &[
        meter(12, "level", "Out"),
        meter(13, "core", "Core").fraction(),
        meter(14, "bend1", "Bend 1").fraction(),
        meter(15, "bend2", "Bend 2").fraction(),
        meter(16, "bend3", "Bend 3").fraction(),
        meter(17, "bend4", "Bend 4").fraction(),
        meter(18, "bend5", "Bend 5").fraction(),
        meter(19, "bend6", "Bend 6").fraction(),
        meter(20, "bend7", "Bend 7").fraction(),
        meter(21, "bend8", "Bend 8").fraction(),
        meter(22, "ring1", "Ring 1").fraction(),
        meter(23, "ring2", "Ring 2").fraction(),
        meter(24, "ring3", "Ring 3").fraction(),
        meter(25, "ring4", "Ring 4").fraction(),
        meter(26, "ring5", "Ring 5").fraction(),
        meter(27, "ring6", "Ring 6").fraction(),
        meter(28, "ring7", "Ring 7").fraction(),
        meter(29, "ring8", "Ring 8").fraction(),
        meter(30, "coils", "Coils").fraction(),
        meter(31, "key1", "Key 1").fraction(),
        meter(32, "key2", "Key 2").fraction(),
        meter(33, "key3", "Key 3").fraction(),
        meter(34, "key4", "Key 4").fraction(),
        meter(35, "key5", "Key 5").fraction(),
        meter(36, "key6", "Key 6").fraction(),
        meter(37, "key7", "Key 7").fraction(),
        meter(38, "key8", "Key 8").fraction(),
    ];

    const CARRIES: Option<Carries> = Some(kit_sound::CARRIES);

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Sounds::new()))
    }

    fn build(parts: &Parts) -> Option<Built> {
        Some(Box::new(
            Sound::kept(parts).map(|sound| Own::of(&sound.body.modes)),
        ))
    }

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/wound.js",
            "text/javascript",
            include_str!("../ui/wound.js"),
        ),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            rendering: false,
            soon: false,
            render: 0,
            played: 0,
            bank: Box::new(Oversampled::new(48_000.0, false, Bank::new(48_000.0))),
            auto: 0,
            auto_for: None,
            voices: [Voice::default(); VOICES],
            winds: [None; VOICES],
            sustain: false,
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            full: 0.0,
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // The steeper filters are later, so where When rendering and When
    // playing stand decides how late it is.
    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        let at = |index: usize| Self::PARAMS[index].plain(settings[index]).round() as usize;
        (self.render, self.played) = (at(RENDER), at(PLAYED));
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |index: usize| Self::PARAMS[index].plain(settings[index]).round() as u32;
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        2 * ((at(RENDER) == 0) as u32 + 2 * at(PLAYED)) + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        let steep = kit::takes_best(self.render, self.rendering, self.played);
        *self.bank = Oversampled::new(
            rate,
            Filters::of(steep, self.soon && !self.rendering),
            Bank::new(rate),
        );
        self.auto_for = None;
        self.voices = [Voice::default(); VOICES];
        self.winds = [None; VOICES];
        self.sustain = false;
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.full = 0.0;
    }

    // The oversampler is late by the same at every rate.
    fn latency(&self) -> u32 {
        self.bank.delay_of_made() as u32
    }

    fn tail(&self) -> u32 {
        // The longest ring there is, held to the end.
        (10.5 * self.rate) as u32 + self.latency()
    }

    fn reset(&mut self) {
        self.bank.reset(Bank::reset);
        self.voices = [Voice::default(); VOICES];
        self.winds = [None; VOICES];
        self.sustain = false;
        self.full = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        let s = Self::settings(block);
        let output = db_to_gain(block.value(OUTPUT));
        let (render, played) = (block.choice(RENDER), block.choice(PLAYED));
        // Played As rendered it is a render at Best, heard.
        let quality = match kit::takes_best(render, self.rendering, played) {
            true => quality(0, 0, true),
            false => quality(block.choice(OVERSAMPLING), render, self.rendering),
        };
        // Everything a sounding note is tuned by is set once a block.
        for v in 0..VOICES {
            if self.voices[v].sounding {
                self.tune(v, &s);
            }
        }
        let auto = self.auto_rate(&s);
        // A render at Best works every partial out to the end of its
        // ring; Light lets go of one rung down under hearing.
        let whole = quality.best;
        self.bank.each(|bank| bank.whole = whole);
        let log2 = match quality.rate {
            Rate::Fixed(log2) => log2,
            Rate::Auto => auto,
        };
        let mut loudest = 0.0f32;
        let mut next_event = 0;
        for i in 0..block.frames() {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                let data = block.events[next_event].data;
                self.hear(data, &s);
                next_event += 1;
            }
            let rung = self.bank.next(0.0, 0.0, log2, |bank, _, _| bank.next());
            let out = rung * HEARD * self.output.next(output);
            loudest = loudest.max(out.abs());
            for ch in 0..block.outputs() {
                block.output(ch)[i] = out;
            }
        }
        while next_event < block.events.len() {
            let data = block.events[next_event].data;
            self.hear(data, &s);
            next_event += 1;
        }
        // What each voice rang at this block, read from the lane heard.
        let inner = self.bank.inner();
        let (rung, period, fullest) = (inner.rung, inner.period, inner.fullest);
        let ringing = (0..VOICES * PARTIALS)
            .filter(|&c| inner.wound[c] && !inner.spent[c])
            .count();
        self.bank.each(|bank| {
            bank.rung = [0.0; VOICES];
            bank.fullest = 0.0;
        });
        for v in 0..VOICES {
            let voice = &mut self.voices[v];
            let rung = rung[v];
            if voice.sounding {
                voice.level = rung;
                if voice.released && rung < QUIET {
                    voice.sounding = false;
                    self.bank.each(|bank| bank.quiet(v));
                }
            }
            let (bend, ring, key) = match voice.sounding {
                true => {
                    let period = period[v];
                    let cents = match period > 0.0 {
                        true => 1200.0 * (1.0 / (period as f32 * hz_of(voice.key))).log2(),
                        false => 0.0,
                    };
                    let bend = (0.5 + 0.5 * cents / BEND_SPAN).clamp(0.0, 1.0);
                    let key = voice.key as f32 / KEYS;
                    (bend as f64, to_fraction(rung * HEARD), key as f64)
                }
                false => (0.0, 0.0, 0.0),
            };
            block.meter(BENDS + v, bend);
            block.meter(RINGS + v, ring);
            block.meter(KEYS_AT + v, key);
        }
        let falls = (-(block.frames() as f32) / (FILL_FALLS * self.rate)).exp();
        self.full = fullest.max(self.full * falls);
        block.meter(COILS, ringing as f64 / (VOICES * PARTIALS) as f64);
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(CORE, self.full as f64);
    }
}

kit_vst3::export!(WoundBells);
kit_clap::export!(WoundBells);
