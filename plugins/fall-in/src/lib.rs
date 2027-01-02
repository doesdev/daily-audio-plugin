//! Fall In: an instrument whose struck notes tune themselves as they
//! ring. A key strikes a body whose overtones lie between the
//! harmonics, and from the strike on each overtone is pulled onto the
//! harmonic nearest it, harder over Settle (`law`, `voice`): the near
//! ones are caught first, the far ones later, and one too far off for
//! the pull goes on beating. What is not yet caught stands to the sides.
//!
//! What is struck can be a sound someone brought in: its overtones as
//! they were found, each as loud and as long as it was in the sound.

pub mod law;
mod voice;

use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Built, Carries, Info, Param, Parts, Plugin, Role, Side};
use kit::{list, meter, range, toggle};
use kit_dsp::{MidSide, Smooth};
use kit_sound::{Sound, Sounds};
use law::{Own, PARTIALS};
use voice::{Shape, Voice};

// Indexes into PARAMS, for `Block`.
pub const BODY: usize = 0;
pub const PULL: usize = 1;
pub const SETTLE: usize = 2;
pub const HOLD: usize = 3;
pub const BRIGHT: usize = 4;
pub const DECAY: usize = 5;
pub const DAMP: usize = 6;
pub const STRAY: usize = 7;
pub const RELEASE: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const BALANCE: usize = 11;
pub const LISTEN: usize = 12;
pub const GUARD: usize = 13;
pub const SLOPE: usize = 14;
pub const SIDES_MAKEUP: usize = 15;
pub const SIDES_TAKEN: usize = 17;
pub const SIDES_HIGHER: usize = 18;
pub const OWN: usize = 16;
// Indexes into METERS: the level, the last note struck, and two for
// each of its overtones.
pub const LEVEL: usize = 0;
pub const CAUGHT: usize = 1;
pub const SINCE: usize = 2;
pub const TOUCH: usize = 3;
pub const OFF_AT: usize = 4;
pub const LOUD_AT: usize = OFF_AT + PARTIALS;
pub const MID: usize = LOUD_AT + PARTIALS;
pub const SIDE: usize = MID + 1;
/// How long Since runs to, to the picture.
pub const MOST_SINCE: f64 = 20.0;

/// How many notes sound at once.
pub const VOICES: usize = 12;
/// The sum of every overtone is brought to about this.
const HEARD: f64 = 0.35;
const EASE_MS: f32 = 20.0;
/// The most samples a voice is run for at once.
const RUN: usize = 64;

pub struct FallIn {
    rate: f32,
    voices: Vec<Voice>,
    sustain: bool,
    // The voice struck last, which the picture shows.
    last: Option<usize>,
    output: Smooth,
    halves: MidSide,
}

impl FallIn {
    fn shape(block: &Block) -> Shape {
        let share = |i: usize| block.value(i) as f64 / 100.0;
        Shape {
            body: block.choice(BODY),
            own: (block.kept::<Option<[Own; PARTIALS]>>().copied().flatten())
                .filter(|_| block.on(OWN)),
            pull: share(PULL) * 0.5,
            settle_s: block.value(SETTLE) as f64 / 1000.0,
            hold: share(HOLD),
            bright: share(BRIGHT),
            decay_s: block.value(DECAY) as f64,
            damp: share(DAMP),
            stray: share(STRAY),
            release_s: block.value(RELEASE) as f64 / 1000.0,
        }
    }

    fn hear(&mut self, data: [u8; 3], s: &Shape) {
        let (kind, key, value) = (data[0] & 0xF0, data[1] & 0x7F, data[2]);
        match (kind, value) {
            (0x90, v) if v > 0 => self.press(key, v, s),
            (0x80, _) | (0x90, _) => {
                let sustain = self.sustain;
                for v in self.voices.iter_mut().filter(|v| v.down && v.key == key) {
                    v.down = false;
                    v.pedalled = sustain;
                    if !sustain {
                        v.let_go(s);
                    }
                }
            }
            (0xB0, _) if key == 64 => {
                self.sustain = value >= 64;
                if !self.sustain {
                    for v in self.voices.iter_mut().filter(|v| v.pedalled) {
                        v.pedalled = false;
                        v.let_go(s);
                    }
                }
            }
            (0xB0, _) if key == 120 || key == 123 => {
                self.sustain = false;
                for v in self.voices.iter_mut().filter(|v| v.on) {
                    v.down = false;
                    v.pedalled = false;
                    v.let_go(s);
                }
            }
            _ => {}
        }
    }

    fn press(&mut self, key: u8, velocity: u8, s: &Shape) {
        let quietest = |held: bool| {
            (0..self.voices.len())
                .filter(|i| self.voices[*i].held() == held)
                .min_by(|a, b| self.voices[*a].level().total_cmp(&self.voices[*b].level()))
        };
        let slot = (self.voices.iter().position(|v| v.on && v.key == key))
            .or_else(|| self.voices.iter().position(|v| !v.on))
            .or_else(|| quietest(false))
            .or_else(|| quietest(true));
        if let Some(slot) = slot {
            self.voices[slot].strike(key, velocity, s);
            self.last = Some(slot);
        }
    }

    fn show(&self, block: &mut Block, s: &Shape) {
        let Some(voice) = self.last.map(|i| &self.voices[i]) else {
            block.meter(CAUGHT, 0.0);
            block.meter(SINCE, 1.0);
            return;
        };
        let seen = voice.seen(s.pull);
        block.meter(CAUGHT, seen.caught);
        block.meter(SINCE, (voice.age / MOST_SINCE).min(1.0));
        block.meter(TOUCH, voice.velocity);
        for k in 0..PARTIALS {
            block.meter(OFF_AT + k, (0.5 + seen.off[k]).clamp(0.0, 1.0));
            block.meter(LOUD_AT + k, to_fraction((seen.loud[k] * 4.0) as f32));
        }
    }
}

impl Plugin for FallIn {
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Fall In",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "An instrument whose struck notes tune themselves as they ring",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.fall-in",
        vst3_processor: [0x2D97_B609, 0x406F_487B, 0xB1D6_7D9F, 0x14E8_D740],
        vst3_controller: [0xAC82_C4E5, 0x69E7_EA5D, 0x0F53_8616, 0x7C8E_568E],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (900, 600),
        min_size: (675, 450),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        list(0, "body", "Body", "Strike", &["Bar", "Bowl", "Drum", "Wire"], law::BOWL)
            .about("What a key strikes, and so where its overtones start between the harmonics"),
        range(1, "pull", "Pull", "Pull", (0.0, 100.0, 70.0), "%")
            .decimals(0)
            .about("How far off its harmonic an overtone can be and still be caught: 100 catches every one"),
        range(2, "settle", "Settle", "Pull", (10.0, 10_000.0, 1500.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long the pull takes to grow to its full strength after a strike"),
        range(3, "hold", "Hold", "Pull", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How much longer a harder strike holds out before it falls in"),
        range(4, "bright", "Bright", "Strike", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How much of the upper overtones a strike rings with; harder strikes ring brighter"),
        range(5, "decay", "Decay", "Ring", (0.2, 30.0, 6.0), "s")
            .skew(2.5)
            .step(0.01)
            .decimals(2)
            .about("How long the note itself rings, to 60 dB down"),
        range(6, "damp", "Damp", "Ring", (0.0, 100.0, 40.0), "%")
            .decimals(0)
            .about("How much sooner the upper overtones die than the note"),
        range(7, "stray", "Strays", "Ring", (0.0, 100.0, 70.0), "%")
            .decimals(0)
            .about("How far to the sides the overtones not yet caught stand; caught ones are in the middle"),
        range(8, "release", "Release", "Ring", (20.0, 5000.0, 600.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long a note takes to die once it is let go"),
        kit::output_level(9),
        kit::bypass(10),
        kit::balance(11),
        kit::listen(12),
        kit::sides_from(13),
        kit::sides_slope(14),
        kit::sides_makeup(15),
        toggle(16, "own", "Own", "Strike", false)
            .about("Strikes the sound you bring in, in place of the body: its overtones, each as loud and as long as it was"),
        // Ids 40 to 69 are the meters'.
        kit::sides_taken(17),
        kit::sides_higher(18),
    ];

    const METERS: &'static [Param] = &[
        meter(40, "level", "Out"),
        meter(41, "caught", "Caught").fraction(),
        meter(42, "since", "Since").fraction(),
        meter(43, "touch", "Touch").fraction(),
        meter(44, "off1", "Off 1").fraction(),
        meter(45, "off2", "Off 2").fraction(),
        meter(46, "off3", "Off 3").fraction(),
        meter(47, "off4", "Off 4").fraction(),
        meter(48, "off5", "Off 5").fraction(),
        meter(49, "off6", "Off 6").fraction(),
        meter(50, "off7", "Off 7").fraction(),
        meter(51, "off8", "Off 8").fraction(),
        meter(52, "off9", "Off 9").fraction(),
        meter(53, "off10", "Off 10").fraction(),
        meter(54, "off11", "Off 11").fraction(),
        meter(55, "off12", "Off 12").fraction(),
        meter(56, "loud1", "Loud 1").fraction(),
        meter(57, "loud2", "Loud 2").fraction(),
        meter(58, "loud3", "Loud 3").fraction(),
        meter(59, "loud4", "Loud 4").fraction(),
        meter(60, "loud5", "Loud 5").fraction(),
        meter(61, "loud6", "Loud 6").fraction(),
        meter(62, "loud7", "Loud 7").fraction(),
        meter(63, "loud8", "Loud 8").fraction(),
        meter(64, "loud9", "Loud 9").fraction(),
        meter(65, "loud10", "Loud 10").fraction(),
        meter(66, "loud11", "Loud 11").fraction(),
        meter(67, "loud12", "Loud 12").fraction(),
        meter(68, "mid", "Mid"),
        meter(69, "side", "Side"),
    ];

    const CARRIES: Option<Carries> = Some(kit_sound::CARRIES);

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Sounds::new()))
    }

    fn build(parts: &Parts) -> Option<Built> {
        Some(Box::new(
            Sound::kept(parts).map(|sound| law::own(&sound.body.modes)),
        ))
    }

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/ladder.js",
            "text/javascript",
            include_str!("../ui/ladder.js"),
        ),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            voices: Vec::new(),
            sustain: false,
            last: None,
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            halves: MidSide::new(48_000.0),
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.voices = (0..VOICES).map(|_| Voice::new(rate as f64)).collect();
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.halves = MidSide::new(rate);
        self.reset();
    }

    fn reset(&mut self) {
        self.voices.iter_mut().for_each(Voice::reset);
        self.sustain = false;
        self.last = None;
    }

    fn tail(&self) -> u32 {
        // The longest Release, to well under hearing.
        (2.0 * 5.0 * self.rate) as u32
    }

    fn process(&mut self, block: &mut Block) {
        let s = Self::shape(block);
        let output = db_to_gain(block.value(OUTPUT));
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        let frames = block.frames();
        let (mut loudest, mut mids, mut sides) = (0.0f32, 0.0f32, 0.0f32);
        let mut next_event = 0;
        let mut i = 0;
        while i < frames {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                self.hear(block.events[next_event].data, &s);
                next_event += 1;
            }
            let till = block
                .events
                .get(next_event)
                .map_or(frames, |e| (e.offset as usize).min(frames));
            let n = RUN.min(till.max(i + 1) - i);
            let (mut mid, mut side) = ([0.0f64; RUN], [0.0f64; RUN]);
            for v in self.voices.iter_mut().filter(|v| v.on) {
                v.sound(&s, &mut mid[..n], &mut side[..n]);
            }
            for k in 0..n {
                let trim = self.output.next(output);
                let m = (mid[k] * HEARD) as f32 * trim;
                let d = (side[k] * HEARD) as f32 * trim;
                // Last of all, which half is heard and how they weigh.
                let (m, d) = self.halves.weigh(m, d, balance, listen);
                mids = mids.max(m.abs());
                sides = sides.max(d.abs());
                let (l, r) = kit_dsp::decode(m, d);
                loudest = loudest.max(l.abs()).max(r.abs());
                block.output(0)[i + k] = l;
                if block.outputs() > 1 {
                    block.output(1)[i + k] = r;
                }
            }
            i += n;
        }
        while next_event < block.events.len() {
            self.hear(block.events[next_event].data, &s);
            next_event += 1;
        }
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(MID, to_fraction(mids));
        block.meter(SIDE, to_fraction(sides));
        self.show(block, &s);
    }
}

kit_vst3::export!(FallIn);
kit_clap::export!(FallIn);
