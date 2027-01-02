//! Roundabout: the beating between notes turned into movement. Two
//! notes a little apart swell and fade together; here each stretch of
//! pitch crosses from one side to the other once for every beat of
//! its own (`ring`), so a detuned chord goes round by itself, slowly
//! in the bass and quickly up high. What moves is put on the sides
//! alone, so mono is the sound as it came in.

pub mod ring;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{
    BandMix, Bands, Follow, Match, MidSide, OF_MIDDLE, Smooth, Transients, decode, encode,
};
use ring::{Asked, MOST_PARTS, Ring};

// Indexes into PARAMS, for `Block`.
pub const SWING: usize = 0;
pub const SWELL: usize = 1;
pub const LOUDEST: usize = 2;
pub const WAY: usize = 3;
pub const SLOWEST: usize = 4;
pub const FASTEST: usize = 5;
pub const REACH: usize = 6;
pub const PARTS: usize = 7;
pub const HOLD: usize = 8;
pub const FROM: usize = 9;
pub const TO: usize = 10;
pub const MIX: usize = 11;
pub const OUTPUT: usize = 12;
pub const BYPASS: usize = 13;
pub const MATCH: usize = 14;
pub const LISTEN: usize = 15;
pub const BALANCE: usize = 16;
pub const GUARD: usize = 17;
pub const KEY: usize = 18;
pub const KEY_OF: usize = 19;
pub const KEY_FROM: usize = 20;
pub const KEY_TO: usize = 21;
pub const KEY_HEAR: usize = 22;
pub const BANDS: usize = 23;
pub const SLOPE: usize = 35;
pub const SIDES_MAKEUP: usize = 36;
pub const SIDES_TAKEN: usize = 37;
pub const SIDES_HIGHER: usize = 38;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
/// Where each part stands, left to right, from here on; and after
/// those, how it stands against its own middle.
pub const PLACES: usize = 2;
pub const STANDS: usize = PLACES + MOST_PARTS;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How much of the sound must be striking for it to be a hit.
const A_HIT: f32 = 0.3;

// A sound held back by a whole number of samples.
struct Wait {
    held: Vec<[f32; 2]>,
    at: usize,
}

impl Wait {
    fn new(by: usize) -> Self {
        Self {
            held: vec![[0.0; 2]; by.max(1)],
            at: 0,
        }
    }

    fn reset(&mut self) {
        self.held.fill([0.0; 2]);
    }

    #[inline]
    fn next(&mut self, x: [f32; 2]) -> [f32; 2] {
        let out = std::mem::replace(&mut self.held[self.at], x);
        self.at = (self.at + 1) % self.held.len();
        out
    }
}

pub struct Roundabout {
    ring: Ring,
    wait: Wait,
    transients: Transients,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    follow: Follow,
    halves: MidSide,
}

// The meters of the parts, which no host needs to show a person but
// the page draws from.
macro_rules! parts {
    ($($id:expr, $place:expr, $stand_id:expr, $stand:expr;)*) => {
        &[
            meter(60, "input", "In"),
            meter(61, "level", "Out"),
            $(meter($id, $place, "Place").fraction(),)*
            $(meter($stand_id, $stand, "Stand").fraction(),)*
        ]
    };
}

impl Plugin for Roundabout {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Roundabout",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The beating between notes turned into movement from side to side",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.roundabout",
        vst3_processor: [0x8947_9AB8, 0xE60D_06D4, 0x3104_097A, 0x6FA9_1811],
        vst3_controller: [0x8972_F104, 0x3A07_E90A, 0xC6BC_A84F, 0x4331_1E9C],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // The listen pills, their line and the meters stand on the
        // glass beside the picture: 536 tall at 820 wide.
        size: (820, 680),
        min_size: (615, 510),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "swing", "Swing", "Movement", (0.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How far from the middle each part of the sound goes as it beats"),
        range(1, "swell", "Swell", "Movement", (-100.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("Under 0 the swell is taken out of the level, so a beat is heard only as movement; over 0 it is deepened"),
        range(2, "loudest", "Loudest at", "Movement", (-100.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("Where a part is when it is loudest: the middle at 0, hard left at -100, hard right at 100"),
        list(3, "way", "Way round", "Movement", &["Every other", "All one way"], 0)
            .about("Whether neighbouring parts go round against each other or all the same way"),
        range(4, "slowest", "Slowest", "Beats", (0.1, 2.0, 0.25), "Hz")
            .skew(2.0).step(0.05)
            .decimals(2)
            .about("The slowest swelling that counts as a beat: slower is the sound's own shape"),
        range(5, "fastest", "Fastest", "Beats", (2.0, 15.0, 8.0), "Hz")
            .step(0.1)
            .decimals(1)
            .about("The fastest swelling that counts as a beat: faster is heard as roughness and left alone"),
        range(6, "reach", "Reach", "Beats", (1.0, 24.0, 5.0), "dB")
            .skew(2.0)
            .step(0.1)
            .decimals(1)
            .about("How deep a beat must be, loudest to quietest, to go half of the way: less and a faint one moves"),
        list(7, "parts", "Parts", "Parts", &["6", "12", "24"], 2)
            .about("How many parts the sound is cut into from low to high, each going round by itself"),
        range(8, "hold", "After a hit", "Beats", (0.0, 1000.0, 60.0), "ms")
            .skew(2.0)
            .step(5.0)
            .decimals(0)
            .floor("Moves too")
            .about("How long everything stands in the middle after a note is struck; at the bottom, hits are thrown aside too"),
        range(9, "move_from", "Moves from", "Parts", (20.0, 2000.0, 80.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Under this nothing moves"),
        range(10, "move_to", "Moves to", "Parts", (500.0, 20_000.0, 20_000.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Over this nothing moves"),
        kit::mix(11),
        range(12, "output", "Output", "Level", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::bypass(13),
        kit::level_match(14),
        kit::listen(15),
        kit::balance(16),
        kit::sides_from(17),
        kit::key(18),
        kit::key_half(19),
        kit::key_from(20),
        kit::key_to(21),
        kit::key_hear(22),
        kit::band_count(23),
        kit::band_border(24, 1),
        kit::band_border(25, 2),
        kit::band_border(26, 3),
        kit::band_border(27, 4),
        kit::band_border(28, 5),
        kit::band_mix(29, 1),
        kit::band_mix(30, 2),
        kit::band_mix(31, 3),
        kit::band_mix(32, 4),
        kit::band_mix(33, 5),
        kit::band_mix(34, 6),
        kit::sides_slope(35),
        kit::sides_makeup(36),
        // Ids 60 and up are the meters'.
        kit::sides_taken(37),
        kit::sides_higher(38),
    ];

    // A sidechain: another track's beats can be what it goes round by.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = parts! {
        70, "place_1", 100, "stand_1";
        71, "place_2", 101, "stand_2";
        72, "place_3", 102, "stand_3";
        73, "place_4", 103, "stand_4";
        74, "place_5", 104, "stand_5";
        75, "place_6", 105, "stand_6";
        76, "place_7", 106, "stand_7";
        77, "place_8", 107, "stand_8";
        78, "place_9", 108, "stand_9";
        79, "place_10", 109, "stand_10";
        80, "place_11", 110, "stand_11";
        81, "place_12", 111, "stand_12";
        82, "place_13", 112, "stand_13";
        83, "place_14", 113, "stand_14";
        84, "place_15", 114, "stand_15";
        85, "place_16", 115, "stand_16";
        86, "place_17", 116, "stand_17";
        87, "place_18", 117, "stand_18";
        88, "place_19", 118, "stand_19";
        89, "place_20", 119, "stand_20";
        90, "place_21", 120, "stand_21";
        91, "place_22", 121, "stand_22";
        92, "place_23", 122, "stand_23";
        93, "place_24", 123, "stand_24";
    };

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/ring.js", "text/javascript", include_str!("../ui/ring.js")),
    ];

    fn new() -> Self {
        // A rate so low that little is kept until the host says what
        // its rate is.
        let rate = 1_000.0;
        let ring = Ring::new(rate);
        Self {
            wait: Wait::new(ring.delay()),
            ring,
            transients: Transients::new(rate),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            follow: Follow::new(rate),
            halves: MidSide::new(rate),
        }
    }

    fn latency(&self) -> u32 {
        (self.ring.delay() + self.bands.delay()) as u32
    }

    // Nothing rings on: the last of the sound is as late as the rest.
    fn tail(&self) -> u32 {
        self.latency()
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.ring = Ring::new(rate);
        self.wait = Wait::new(self.ring.delay());
        self.transients = Transients::new(rate);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.follow = Follow::new(rate);
        self.halves = MidSide::new(rate);
    }

    fn reset(&mut self) {
        self.ring.reset();
        self.wait.reset();
        self.transients.reset();
        self.bands.reset();
        self.follow.reset();
        self.halves.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let share = |i: usize| block.value(i) as f64 / 100.0;
        // The parts are worked a frame at a time, so a moved setting
        // is faded to by the frames themselves.
        let asked = Asked {
            swing: share(SWING),
            swell: share(SWELL),
            loudest: share(LOUDEST),
            other: block.choice(WAY) == 0,
            slowest: block.value(SLOWEST) as f64,
            fastest: block.value(FASTEST) as f64,
            reach: block.value(REACH) as f64,
            parts: block.choice(PARTS),
            hold: block.value(HOLD) as f64 * 0.001,
            from: block.value(FROM) as f64,
            to: block.value(TO) as f64,
        };

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            // The beats gone round by are this sound's own, or with
            // the sidechain on the routed track's and none of this
            // sound's: the half asked for, between the pitches asked
            // for.
            let listened = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, listened.raw);
            if asked.hold > 0.0 && self.transients.next(listened.one, listened.one).share > A_HIT {
                self.ring.strike();
            }
            let (mid, _) = encode(ins[0], ins[1]);
            let (to_side, to_mid) = self.ring.next(mid, listened.one, &asked);
            // The sound itself is only made to wait. What goes round
            // is added to the sides, opposite on the two, so it is
            // gone in mono.
            let dry = self.wait.next(ins);
            let wet = [
                dry[0] + (to_mid + to_side) as f32,
                dry[1] + (to_mid - to_side) as f32,
            ];
            let came = self.matcher.came(0, dry[0]) + self.matcher.came(1, dry[1]);
            let mut outs = [0.0f32; 2];
            let mut sent = 0.0;
            for ch in 0..2 {
                outs[ch] = self.bands.next(ch, dry[ch], wet[ch]);
                sent += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            let came = self.bands.wait(0, came);
            let output = output * self.matcher.next(came, sent, matching);
            // Soloing and weighing the halves come last, after the
            // level is matched on the whole: a solo is for hearing.
            let (mid, side) = encode(outs[0], outs[1]);
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (left, right) = decode(mid, side);
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => [left * output, right * output],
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
        for index in 0..MOST_PARTS {
            // A part with nothing in it has no swell: nought, which
            // one that is heard never quite is.
            let (place, stand) = match self.ring.part(index) {
                Some((place, stands)) => {
                    (0.5 + 0.5 * place * asked.swing, 0.1 + 0.45 * (1.0 + stands))
                }
                None => (0.5, 0.0),
            };
            block.meter(PLACES + index, place);
            block.meter(STANDS + index, stand);
        }
    }
}
// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
// A mono sidechain answers for both sides.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block
        .key(ch)
        .map_or(0.0, |buf| buf.get(i).copied().unwrap_or(0.0))
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Roundabout);
kit_clap::export!(Roundabout);
