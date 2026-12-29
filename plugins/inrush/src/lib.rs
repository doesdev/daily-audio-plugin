//! Inrush: every key switches a transformer on, and what is heard is
//! the iron. Iron stretches a little as it is magnetised, either way,
//! and shrinks back as the flux falls away (magnetostriction), which
//! is why a mains transformer hums at twice the mains. Each key drives
//! its own winding at half its pitch, so the core's stretch lands on
//! the key, and the stretch rings a stack of plates the cores are
//! bolted to, some loose enough to rattle.
//!
//! What makes it an instrument is the switching on. Flux is the
//! voltage added up, so a winding switched on as its voltage crosses
//! nought starts its swing from where the core was, not from the
//! middle: the flux runs a whole swing off centre, the core is driven
//! past full, and it takes the winding's resistance a while to bring
//! it back (the inrush current every power engineer guards against).
//! While it is off centre the core stretches more one way than the
//! other, which is heard as a growl an octave under the note, buzzing
//! where the core is full, and the note settles onto its hum as the
//! flux drifts back. A core let go keeps some of the magnetisation it
//! was cut off at, and the next note on that key starts from there.
//!
//! A sound someone brought in can be bolted to the cores as well
//! (`own`): the jump of a core switched on strikes it at the key, and
//! the hum is what is left as it dies.

mod own;

use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Built, Carries, Info, Param, Parts, Plugin, Rate, Role, Side};
use kit::{meter, quality, range, toggle};
use kit_dsp::{Bend, Filters, Need, Oversampled, Ringing, Smooth, iron_curve};
use kit_sound::{Sound, Sounds};
pub use own::Own;

// Indexes into PARAMS, for `Block`.
pub const FILL: usize = 0;
pub const INRUSH: usize = 1;
pub const SETTLE: usize = 2;
pub const MEMORY: usize = 3;
pub const TOUCH: usize = 4;
pub const STACK: usize = 5;
pub const STACK_DECAY: usize = 6;
pub const LOOSE: usize = 7;
pub const RELEASE: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const OVERSAMPLING: usize = 11;
pub const RENDER: usize = 12;
pub const FILTERS: usize = 13;
pub const PLAYED: usize = 14;
pub const OWN: usize = 15;
pub const RING: usize = 16;
// Indexes into METERS: the level, how full the fullest core is, then
// each voice's flux: where its swing is centred, how far it swings,
// and its key.
pub const LEVEL: usize = 0;
pub const CORE: usize = 1;
pub const OFFSETS: usize = 2;
pub const SWINGS: usize = OFFSETS + VOICES;
pub const KEYS_AT: usize = SWINGS + VOICES;

/// How many notes sound at once.
pub const VOICES: usize = 8;

/// The keys that sound: a piano's 88, A0 to C8.
pub const LOWEST_KEY: u8 = 21;
pub const HIGHEST_KEY: u8 = 108;

/// The flux meters' span either way, on the core's own scale (where
/// one is where it is full): an offset's fraction of a half is the
/// middle, nought this far under it and one this far over.
pub const SPAN: f64 = 2.5;
/// The key meters' span: a fraction is a key over 128.
pub const KEYS: f64 = 128.0;

/// How much more current a full core draws than an empty one for the
/// same flux past full: what makes a core driven past full come back
/// to the middle far faster than one that is not.
pub const FULL_DRAW: f64 = 30.0;

/// How loud the stretch is heard, against a stretch of one (a core
/// swung from empty to full): low enough that eight loud notes stay
/// under full scale.
pub const HEARD: f64 = 0.15;

/// How fast the stretch's resting point follows it, in hertz: a
/// stretch that stands still is not heard, only one that moves.
const REST_HZ: f64 = 4.0;

/// The plates strike something as stiff as this many times their own
/// spring.
const CONTACT: f64 = 200.0;
/// How much of a blow a strike takes in: little, so a plate bounces
/// back off and strikes again, which is the buzz.
const BOUNCE: f64 = 0.1;
/// How firmly a loose plate is held to the stack, against the stack's
/// own spring: weakly, so it can be thrown.
const PLATE_HOLD: f64 = 0.1;
/// How much of what is heard the loose plates are.
const LOOSE_SHARE: f64 = 0.3;
/// The highest Stack, against the rate.
const STACK_OF_RATE: f64 = 0.4;
/// The highest overtone of a sound that is rung, against the host's
/// rate, and the longest any rings held, in seconds.
const HIGHEST_OF_RATE: f32 = 0.4;
const LONGEST_S: f32 = 10.0;
// How often what has rung down is looked for, in samples of the bank.
const LOOKS: u32 = 64;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the core's meter takes to fall back, in seconds.
const FILL_FALLS: f32 = 0.3;

/// The pitch a key sounds at.
pub fn hz_of(key: u8) -> f64 {
    440.0 * 2f64.powf((key as f64 - 69.0) / 12.0)
}

/// How far a key's core swings once settled, on the core's own scale
/// (one is full), at Fill `fill` and Touch `touch` (both 0 to 1) for
/// a velocity of `velocity`, 0 to 1. With no Touch every note swings
/// Fill; with all of it a soft note swings a tenth as far.
pub fn swing_of(fill: f64, touch: f64, velocity: f64) -> f64 {
    let soft = 1.0 - 0.9 * touch.clamp(0.0, 1.0);
    fill * (soft + (1.0 - soft) * velocity.clamp(0.0, 1.0))
}

/// Where the flux's swing is centred the moment a key is switched on:
/// what the core kept, `kept`, and how far the switching left it off
/// centre, which at Inrush `inrush` (0 to 1) is that much of a whole
/// swing. At one the key is switched on as its voltage crosses
/// nought, the worst moment; at nought at its peak, with no inrush.
pub fn offset_at_switch(swing: f64, inrush: f64, kept: f64) -> f64 {
    kept + swing * inrush.clamp(0.0, 1.0)
}

/// How magnetised a core is at flux `flux`, from minus one to one:
/// the kit's nickel curve, straight until it turns at one.
pub fn magnetised(flux: f64) -> f64 {
    iron_curve(flux as f32, 1.0, 0.0) as f64
}

/// How far a core stretches at flux `flux`: the square of how
/// magnetised it is, whichever way.
pub fn stretch(flux: f64) -> f64 {
    let m = magnetised(flux);
    m * m
}

/// The current a winding draws to hold flux `flux`, on the scale
/// where an empty core draws its flux: a full core draws far more.
pub fn drawn(flux: f64) -> f64 {
    drawn_at(flux, magnetised(flux))
}

// The same, with how magnetised the core is at `flux` already worked
// out, as each sample has it.
#[inline]
fn drawn_at(flux: f64, magnetised: f64) -> f64 {
    flux + FULL_DRAW * (flux - magnetised)
}

/// How the plates are set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plates {
    /// The stack's own ring, in hertz, and how long it takes to fall
    /// 60 dB, in seconds.
    pub stack: f64,
    pub decay: f64,
    /// Loose, 0 to 1.
    pub loose: f64,
}

impl Default for Plates {
    fn default() -> Self {
        Self {
            stack: 2500.0,
            decay: 0.03,
            loose: 0.2,
        }
    }
}

/// How far a loose plate may travel before it strikes, at Loose
/// `loose`: none loose at nought, then from a fiftieth of the widest
/// stretch, where the plates touch and buzz softly, to a half.
pub fn gap(loose: f64) -> Option<f64> {
    match loose {
        l if l <= 0.0 => None,
        l => {
            let open = l.min(1.0);
            Some(0.02 + 0.48 * open * open)
        }
    }
}

/// One key's winding and core. Everything kept between samples is a
/// double: the flux is many times the steps it is made of.
#[derive(Clone, Copy, Default)]
struct Winding {
    // Whether it is switched on, or ringing down after its key.
    on: bool,
    // Its voltage's phase, at half the key's pitch, as a sine and a
    // cosine turned a little each sample, and how far: a turn is a
    // multiply where a sine of the phase is a call.
    sin: f64,
    cos: f64,
    turn_sin: f64,
    turn_cos: f64,
    hz: f64,
    // The swing it is driven to, and the swing now: the same while the
    // key is held, falling to nought once it is let go.
    swing: f64,
    driven: f64,
    // How much of the swing goes a sample while the key is let go.
    fading: f64,
    flux: f64,
    // How magnetised the core was at the last sample.
    magnetised: f64,
    // The stretch's own resting point.
    rest: f64,
    // How loud its hum is heard: whole, but for one with a sound on it.
    hum: f64,
}

impl Winding {
    fn tune(&mut self, rate: f64) {
        let turn = std::f64::consts::TAU * self.hz * 0.5 / rate;
        (self.turn_sin, self.turn_cos) = turn.sin_cos();
    }
}

/// Below this a let-go winding's stretch is still from rest, and it is
/// let go of altogether: some 140 dB under a full stretch.
const STILL: f64 = 1e-7;

/// Every key's winding, and the stack of plates their cores are
/// bolted to, run at whatever rate the stretch needs.
#[derive(Clone, Copy)]
struct Bank {
    rate: f64,
    windings: [Winding; VOICES],
    // What rings of the sound on each core, how many samples until what
    // has rung down is looked for, and whether it is all kept, as a
    // render at Best has it.
    ringing: [Ringing; VOICES],
    until: u32,
    whole: bool,
    // What a winding's resistance takes of its flux each second.
    settle: f64,
    rest_pole: f64,
    release_s: f64,
    // The plates.
    plates: Plates,
    at: f64,
    speed: f64,
    plate: f64,
    plate_speed: f64,
    spring: f64,
    damping: f64,
    // How much of the plates' own ring is heard: the stack rings by
    // about the root of how sharply it is tuned over the stretch.
    ring_share: f64,
    gap: Option<f64>,
    steps: usize,
    dt: f64,
    // How far each winding's swing sits off centre now, for the
    // meters, and how full the fullest core has been since asked.
    offsets: [f64; VOICES],
    fullest: f64,
}

impl Bank {
    fn new(rate: f32) -> Self {
        let mut bank = Self {
            rate: rate as f64,
            windings: [Winding::default(); VOICES],
            ringing: [Ringing::NONE; VOICES],
            until: LOOKS,
            whole: false,
            settle: 1.0 / 0.4,
            rest_pole: 0.0,
            release_s: 0.15,
            plates: Plates::default(),
            at: 0.0,
            speed: 0.0,
            plate: 0.0,
            plate_speed: 0.0,
            spring: 0.0,
            damping: 0.0,
            ring_share: 0.0,
            gap: None,
            steps: 1,
            dt: 0.0,
            offsets: [0.0; VOICES],
            fullest: 0.0,
        };
        bank.retune(rate);
        bank
    }

    fn reset(&mut self) {
        self.windings = [Winding::default(); VOICES];
        self.ringing = [Ringing::NONE; VOICES];
        (self.at, self.speed, self.plate, self.plate_speed) = (0.0, 0.0, 0.0, 0.0);
        self.offsets = [0.0; VOICES];
        self.fullest = 0.0;
    }

    fn set_plates(&mut self, plates: Plates) {
        self.plates = plates;
        let rate = self.rate;
        let tau = std::f64::consts::TAU;
        let hz = plates.stack.clamp(1.0, rate * STACK_OF_RATE);
        let w = tau * hz;
        self.spring = w * w;
        // Falls 60 dB over Decay: a thousandth in amplitude.
        self.damping = 2.0 * 1000f64.ln() / plates.decay.max(1e-3);
        let q = (w / self.damping).max(1.0);
        self.ring_share = 1.0 / q.sqrt();
        self.gap = gap(plates.loose);
        // The strike is the stiffest thing in it, so it sets how many
        // steps a sample takes for the sums to hold.
        let stiffest = w * (CONTACT + 1.0).sqrt();
        self.steps = ((stiffest / rate / 0.5).ceil() as usize).clamp(1, 64);
        self.dt = 1.0 / (rate * self.steps as f64);
    }

    fn switch_on(&mut self, v: usize, key: u8, swing: f64, offset: f64, hum: f64) {
        let rate = self.rate;
        let w = &mut self.windings[v];
        // Switched on where the voltage is a sine's `turned` along, so
        // the flux, which is the voltage added up, has to swing about
        // `offset` from the start.
        w.on = true;
        w.hz = hz_of(key);
        w.tune(rate);
        (w.sin, w.cos) = (0.0, 1.0);
        w.swing = swing;
        w.driven = swing;
        w.fading = 0.0;
        // At phase nought the flux the swing alone would have is
        // nought, so the flux starts at the offset itself.
        w.flux = offset;
        w.magnetised = magnetised(offset);
        w.rest = stretch(offset) + 0.5 * swing * swing;
        w.hum = hum;
    }

    // The key let go: its voltage falls to nought over Release.
    fn let_go(&mut self, v: usize) {
        let w = &mut self.windings[v];
        let samples = (self.release_s * self.rate).max(1.0);
        w.swing = 0.0;
        w.fading = w.driven / samples;
    }

    fn quiet(&mut self, v: usize) {
        self.windings[v] = Winding::default();
        self.offsets[v] = 0.0;
    }

    #[inline]
    fn next(&mut self) -> f32 {
        let dt = 1.0 / self.rate;
        let settle = self.settle * dt;
        let mut pull = 0.0;
        // How much of the hum is not heard, though it shakes the plates.
        let mut hushed = 0.0;
        let mut fullest = self.fullest;
        for (v, w) in self.windings.iter_mut().enumerate() {
            if !w.on {
                continue;
            }
            if w.swing < w.driven {
                w.driven = (w.driven - w.fading).max(w.swing);
            }
            // The voltage added up: exactly what a sine of the swing's
            // size adds over the sample, less what the winding's
            // resistance takes back by the current it draws.
            let was = w.sin;
            (w.sin, w.cos) = (
                w.sin * w.turn_cos + w.cos * w.turn_sin,
                w.cos * w.turn_cos - w.sin * w.turn_sin,
            );
            // Once its voltage has fallen away the winding is open: no
            // current flows, so nothing takes the flux back, and the
            // core holds it.
            if w.driven > 0.0 {
                let drew = drawn_at(w.flux, w.magnetised);
                w.flux += w.driven * (w.sin - was) - settle * drew;
            }
            w.magnetised = magnetised(w.flux);
            let s = w.magnetised * w.magnetised;
            fullest = fullest.max(w.magnetised.abs());
            w.rest += (s - w.rest) * (1.0 - self.rest_pole);
            pull += s - w.rest;
            hushed += (s - w.rest) * (1.0 - w.hum);
            self.offsets[v] = w.flux - w.driven * w.sin;
            // Let go, with its voltage gone and its stretch at rest,
            // it is still and no longer worked out. The turned sine
            // and cosine are held to a circle once in a while.
            if w.driven <= 0.0 && w.swing <= 0.0 && (s - w.rest).abs() < STILL {
                *w = Winding::default();
                self.offsets[v] = 0.0;
            } else if w.sin.abs() < w.turn_sin {
                let r = (w.sin * w.sin + w.cos * w.cos).sqrt();
                (w.sin, w.cos) = (w.sin / r, w.cos / r);
            }
        }
        self.fullest = fullest;
        // What rings of a sound is heard by itself, and shakes the
        // plates less than the hum they are made for.
        let mut rings = 0.0;
        for ringing in self.ringing.iter_mut().filter(|r| r.is_live()) {
            rings += ringing.ring() as f64;
        }
        pull += own::SHAKES * rings;
        self.until -= 1;
        if self.until == 0 {
            self.until = LOOKS;
            let whole = self.whole;
            self.ringing.iter_mut().for_each(|r| r.settle(whole));
        }
        let mut blows = 0.0;
        for _ in 0..self.steps {
            // The stack: a spring with a ring of its own, pulled by
            // the stretch.
            let thrown = self.spring * (pull - self.at) - self.damping * self.speed;
            self.speed += thrown * self.dt;
            self.at += self.speed * self.dt;
            // A loose plate rides the stack on a weak hold of its own
            // and meets its neighbour past its gap.
            if let Some(gap) = self.gap {
                let hold = self.spring * PLATE_HOLD;
                let mut push = -thrown - hold * self.plate - self.damping * 2.0 * self.plate_speed;
                let over = self.plate.abs() - gap;
                if over > 0.0 {
                    let stiff = self.spring * CONTACT;
                    let blow = stiff * over * self.plate.signum()
                        + BOUNCE * stiff.sqrt() * self.plate_speed;
                    push -= blow;
                    blows += blow;
                }
                self.plate_speed += push * self.dt;
                self.plate += self.plate_speed * self.dt;
            }
        }
        // The iron's stretch is heard as it is, with the stack's own
        // ring on it, and a strike as the blow itself.
        let rung = pull + (self.at - pull) * self.ring_share;
        let struck = blows / (self.steps as f64 * self.spring) * LOOSE_SHARE;
        ((rung - hushed + (1.0 - own::SHAKES) * rings + struck) * HEARD) as f32
    }
}

impl Bend for Bank {
    fn retune(&mut self, rate: f32) {
        let old = self.rate;
        self.rate = rate as f64;
        self.rest_pole = (-std::f64::consts::TAU * REST_HZ / self.rate).exp();
        // The phases are in turns of a sine, so only how far each
        // turns a sample changes.
        let rate = self.rate;
        for w in self.windings.iter_mut() {
            w.tune(rate);
            w.fading *= old / rate;
        }
        self.set_plates(self.plates);
        self.ringing
            .iter_mut()
            .for_each(|r| r.turn_again(rate as f32));
    }
}

/// One key held, or ringing down after it was let go.
#[derive(Clone, Copy, Default)]
struct Voice {
    key: u8,
    sounding: bool,
    released: bool,
    pedalled: bool,
    // When it was switched on, in samples, for taking the oldest.
    since: u64,
    // The sound it struck, if any: it rings on as that whatever is
    // brought in or taken out since. And what it was last tuned by: how
    // many times as long as it did it rings, and the most seconds.
    own: Option<Own>,
    tuned: (f32, f32),
}

/// The settings a note and a block read, in their working terms.
#[derive(Clone, Copy)]
struct Settings {
    fill: f64,
    inrush: f64,
    settle_s: f64,
    memory: f64,
    touch: f64,
    plates: Plates,
    release_s: f64,
    ring: f32,
    // The sound a key strikes, where there is one and it is on.
    own: Option<Own>,
}

pub struct Inrush {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    render_best: bool,
    bank: Oversampled<Bank>,
    voices: [Voice; VOICES],
    // What each key's core kept when it was last let go, on the
    // core's own scale, either way.
    kept: [f64; 128],
    sustain: bool,
    clock: u64,
    output: Smooth,
    full: f32,
}

impl Inrush {
    fn settings(block: &Block) -> Settings {
        Settings {
            fill: block.value(FILL) as f64 / 100.0,
            inrush: block.value(INRUSH) as f64 / 100.0,
            settle_s: block.value(SETTLE) as f64 / 1000.0,
            memory: block.value(MEMORY) as f64 / 100.0,
            touch: block.value(TOUCH) as f64 / 100.0,
            plates: Plates {
                stack: block.value(STACK) as f64,
                decay: block.value(STACK_DECAY) as f64 / 1000.0,
                loose: block.value(LOOSE) as f64 / 100.0,
            },
            release_s: block.value(RELEASE) as f64 / 1000.0,
            ring: block.value(RING) / 100.0,
            own: (block.kept::<Option<Own>>().copied().flatten()).filter(|_| block.on(OWN)),
        }
    }

    // The rate the stretch needs from the settings alone: the hardest
    // swing a key can be switched on at, past full, at the highest
    // key. A note sounding is never moved to another rate by what it
    // does, only by a setting moved.
    fn auto_rate(&self, s: &Settings) -> usize {
        let reach = s.fill * (1.0 + s.inrush) + s.memory;
        // The stretch is a square of the curve, so it moves at the
        // key's pitch and reaches twice as far up. The plates' strikes
        // are a buzz far quieter than the hum and are left out.
        Need::wanted(self.rate, reach as f32 * 2.0, hz_of(HIGHEST_KEY) as f32)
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
                            self.voices[v].pedalled = false;
                            self.release(v, s);
                        }
                    }
                }
            }
            (0xB0, _) if key == 120 || key == 123 => {
                self.sustain = false;
                for v in 0..VOICES {
                    if self.voices[v].sounding && !self.voices[v].released {
                        self.release(v, s);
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
        let oldest = || (0..VOICES).min_by_key(|&v| voices[v].since).unwrap_or(0);
        let v = same.or_else(free).unwrap_or_else(oldest);
        // A voice taken from a key still sounding leaves that key's
        // core as it was cut off.
        if self.voices[v].sounding && !self.voices[v].released {
            self.keep(v, s);
        }
        let swing = swing_of(s.fill, s.touch, velocity as f64 / 127.0);
        let offset = offset_at_switch(swing, s.inrush, self.kept[key as usize]);
        // The same sound struck again on its key adds to what rings of
        // it; anything else starts still.
        let was = &self.voices[v];
        let rings_on = was.sounding && was.key == key && was.own == s.own;
        self.voices[v] = Voice {
            key,
            sounding: true,
            released: false,
            pedalled: false,
            since: self.clock,
            own: s.own,
            tuned: (0.0, 0.0),
        };
        self.clock += 1;
        let hum = s.own.map_or(1.0, |_| own::HUM);
        self.bank.each(|bank| {
            bank.quiet(v);
            bank.switch_on(v, key, swing, offset, hum);
            if !rings_on {
                bank.ringing[v] = Ringing::NONE;
            }
        });
        self.tune(v, s);
        if s.own.is_some() {
            let blow = own::blow(magnetised(offset));
            self.bank.each(|bank| bank.ringing[v].strike(|_| blow));
        }
    }

    // Voice `v`'s sound rung for as long as Ring says, and once its key
    // is let go for Release at most.
    fn tune(&mut self, v: usize, s: &Settings) {
        let voice = &mut self.voices[v];
        let Some(own) = voice.own else { return };
        let most = match voice.released {
            true => s.release_s as f32,
            false => LONGEST_S,
        };
        // This is asked every block, and most of them nothing has moved.
        if voice.tuned == (s.ring, most) {
            return;
        }
        voice.tuned = (s.ring, most);
        let (hz, highest) = (hz_of(voice.key), HIGHEST_OF_RATE * self.rate);
        self.bank.each(|bank| {
            own.tune(&mut bank.ringing[v], hz, highest, s.ring, most);
            bank.ringing[v].turn_again(bank.rate as f32);
        });
    }

    // What voice `v`'s core keeps of where it was cut off: Memory's
    // share of how magnetised it was, either way.
    fn keep(&mut self, v: usize, s: &Settings) {
        let flux = self.bank.inner().windings[v].flux;
        self.kept[self.voices[v].key as usize] = s.memory * magnetised(flux);
    }

    fn release(&mut self, v: usize, s: &Settings) {
        self.keep(v, s);
        self.voices[v].released = true;
        self.bank.each(|bank| bank.let_go(v));
        self.tune(v, s);
    }

    // A key let go: its winding is switched off from that sample, not
    // the next block's, so the size of a block is never heard.
    fn lift(&mut self, key: u8, s: &Settings) {
        for v in 0..VOICES {
            let voice = &self.voices[v];
            if !voice.sounding || voice.key != key || voice.released {
                continue;
            }
            match self.sustain {
                true => self.voices[v].pedalled = true,
                false => self.release(v, s),
            }
        }
    }
}

impl Plugin for Inrush {
    // Notes from a modelled object, played: a synth.
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Inrush",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Every key switches a transformer on, and the iron is heard",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.inrush",
        vst3_processor: [0x5F3A_7ECD, 0x1AAF_8825, 0x26D2_A47C, 0xD4DF_DB23],
        vst3_controller: [0x034C_FE33, 0xDCD4_BF03, 0xF189_8F06, 0xE928_305B],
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
        range(0, "fill", "Fill", "Core", (10.0, 100.0, 60.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How full a key's core runs once its note has settled, played hard: past about 80% the hum itself buzzes")
            ,
        range(1, "inrush", "Inrush", "Core", (0.0, 100.0, 90.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How near the worst moment each key is switched on: the further, the further off centre the flux starts and the louder the growl an octave under the note")
            ,
        range(2, "settle", "Settle", "Core", (20.0, 4000.0, 400.0), "ms")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("How long the flux takes to drift back to the middle once the core is no longer full: how long the growl lasts")
            ,
        range(3, "memory", "Memory", "Core", (0.0, 100.0, 40.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How much a key's core keeps of where its last note was cut off: the next note on that key starts from there, with more growl or less")
            ,
        range(4, "touch", "Touch", "Core", (0.0, 100.0, 70.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How much how hard a key is played changes how full its core runs. At nothing every note runs at Fill")
            ,
        range(5, "stack", "Stack", "Plates", (100.0, 8000.0, 2500.0), "Hz")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("The pitch the stack of plates rings at: the hum's harmonics nearest it ring out")
            ,
        range(6, "stack_decay", "Decay", "Plates", (5.0, 500.0, 30.0), "ms")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("How long the plates ring on once moved, to fall 60 dB")
            ,
        range(7, "loose", "Loose", "Plates", (0.0, 100.0, 20.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How loose the plates are: the gap they cross before they rattle on each other")
            ,
        range(8, "release", "Release", "Core", (5.0, 2000.0, 150.0), "ms")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("How long a winding's voltage takes to fall away once its key is let go")
            ,
        kit::output_level(9),
        kit::bypass(10),
        kit::oversampling(11),
        kit::render_quality(12),
        kit::filters(39),
        kit::play_best(40),
        toggle(41, "own", "Own", "Plates", false)
            .about("Bolts the sound you bring in to every key's core: switching a key on strikes it at the key, the harder the further off centre the flux starts, and the hum is left as it dies"),
        range(42, "ring", "Ring", "Plates", (10.0, 400.0, 100.0), "%")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("How long the sound you bring in rings, against how long it did, up to ten seconds")
            ,
    ];

    const METERS: &'static [Param] = &[
        meter(13, "level", "Out"),
        meter(14, "core", "Core").fraction(),
        meter(15, "offset1", "Offset 1").fraction(),
        meter(16, "offset2", "Offset 2").fraction(),
        meter(17, "offset3", "Offset 3").fraction(),
        meter(18, "offset4", "Offset 4").fraction(),
        meter(19, "offset5", "Offset 5").fraction(),
        meter(20, "offset6", "Offset 6").fraction(),
        meter(21, "offset7", "Offset 7").fraction(),
        meter(22, "offset8", "Offset 8").fraction(),
        meter(23, "swing1", "Swing 1").fraction(),
        meter(24, "swing2", "Swing 2").fraction(),
        meter(25, "swing3", "Swing 3").fraction(),
        meter(26, "swing4", "Swing 4").fraction(),
        meter(27, "swing5", "Swing 5").fraction(),
        meter(28, "swing6", "Swing 6").fraction(),
        meter(29, "swing7", "Swing 7").fraction(),
        meter(30, "swing8", "Swing 8").fraction(),
        meter(31, "key1", "Key 1").fraction(),
        meter(32, "key2", "Key 2").fraction(),
        meter(33, "key3", "Key 3").fraction(),
        meter(34, "key4", "Key 4").fraction(),
        meter(35, "key5", "Key 5").fraction(),
        meter(36, "key6", "Key 6").fraction(),
        meter(37, "key7", "Key 7").fraction(),
        meter(38, "key8", "Key 8").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/flux.js", "text/javascript", include_str!("../ui/flux.js")),
    ];

    const CARRIES: Option<Carries> = Some(kit_sound::CARRIES);

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Sounds::new()))
    }

    fn build(parts: &Parts) -> Option<Built> {
        Some(Box::new(
            Sound::kept(parts).map(|sound| Own::of(&sound.body)),
        ))
    }

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            rendering: false,
            soon: false,
            played: false,
            render_best: true,
            bank: Oversampled::new(48_000.0, false, Bank::new(48_000.0)),
            voices: [Voice::default(); VOICES],
            kept: [0.0; 128],
            sustain: false,
            clock: 0,
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            full: 0.0,
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // The steeper filters are later, so where When rendering stands
    // decides how late a render is.
    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let render = Self::PARAMS[RENDER].plain(settings[RENDER]);
        self.render_best = render.round() as usize == 0;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let render = Self::PARAMS[RENDER].plain(settings[RENDER]);
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        let played = (Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5) as u32;
        4 * ((render.round() as usize == 0) as u32) + 2 * played + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        let steep = self.played || self.rendering && self.render_best;
        self.bank = Oversampled::new(
            rate,
            Filters::of(steep, self.soon && !self.rendering),
            Bank::new(rate),
        );
        self.voices = [Voice::default(); VOICES];
        self.kept = [0.0; 128];
        self.sustain = false;
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.full = 0.0;
    }

    fn latency(&self) -> u32 {
        self.bank.delay_of_made() as u32
    }

    fn tail(&self) -> u32 {
        // The longest release, twice for a sound to be well under
        // hearing, and the plates' longest ring.
        (4.6 * self.rate) as u32 + self.latency()
    }

    fn reset(&mut self) {
        self.bank.reset(Bank::reset);
        self.voices = [Voice::default(); VOICES];
        self.kept = [0.0; 128];
        self.sustain = false;
        self.full = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        let s = Self::settings(block);
        let output = db_to_gain(block.value(OUTPUT));
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let settle = 1.0 / s.settle_s.max(1e-3);
        let (plates, release_s, whole) = (s.plates, s.release_s, quality.best);
        self.bank.each(|bank| {
            bank.whole = whole;
            bank.settle = settle;
            bank.release_s = release_s;
            if bank.plates != plates {
                bank.set_plates(plates);
            }
        });
        for v in 0..VOICES {
            self.tune(v, &s);
        }
        let log2 = match quality.rate {
            Rate::Fixed(log2) => log2,
            Rate::Auto => self.auto_rate(&s),
        };
        let mut loudest = 0.0f32;
        let mut next_event = 0;
        for i in 0..block.frames() {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                let data = block.events[next_event].data;
                self.hear(data, &s);
                next_event += 1;
            }
            let made = self.bank.next(0.0, 0.0, log2, |bank, _, _| bank.next());
            let out = made * self.output.next(output);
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
        let inner = self.bank.inner();
        let (windings, offsets, fullest) = (inner.windings, inner.offsets, inner.fullest);
        let rings = inner.ringing.each_ref().map(Ringing::is_live);
        self.bank.each(|bank| bank.fullest = 0.0);
        for v in 0..VOICES {
            let w = windings[v];
            // A released winding whose voltage has fallen away is
            // free; the plates ring on without it.
            // A let-go winding the bank has found still is free, once
            // what it struck has rung down as well.
            if self.voices[v].sounding && self.voices[v].released && !w.on && !rings[v] {
                self.voices[v].sounding = false;
            }
            let voice = &self.voices[v];
            // A note is drawn while its winding is driven; one let go
            // and fallen silent is not, though its stack rings on.
            let (offset, swing, key) = match voice.sounding && w.driven > 0.0 {
                true => (
                    (0.5 + offsets[v] / (2.0 * SPAN)).clamp(0.0, 1.0),
                    (w.driven / SPAN).clamp(0.0, 1.0),
                    voice.key as f64 / KEYS,
                ),
                false => (0.0, 0.0, 0.0),
            };
            block.meter(OFFSETS + v, offset);
            block.meter(SWINGS + v, swing);
            block.meter(KEYS_AT + v, key);
        }
        let falls = (-(block.frames() as f32) / (FILL_FALLS * self.rate)).exp();
        self.full = (fullest as f32).max(self.full * falls);
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(CORE, self.full as f64);
    }
}

kit_vst3::export!(Inrush);
kit_clap::export!(Inrush);
