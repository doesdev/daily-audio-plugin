//! Kit Room: the kit's reverb, alone. Every plugin of this line that
//! puts a sound in a room does it with `kit_dsp::Reverb`; this is
//! that room with nothing in front of it and nothing after, so it can
//! be had on its own, and free. Its settings are the room's own: how
//! big it is, how long it rings at each of five pitches, how far its
//! lines wander, and a freeze.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, meter, range, toggle};
use kit_dsp::{BandMix, Bands, Match, Reverb, Room, Smooth};

// Indexes into PARAMS, for `Block`.
pub const SIZE: usize = 0;
/// The first of the five decay times; the rest follow it in order of
/// pitch: 63 Hz, 250 Hz, 1 kHz, 4 kHz and 16 kHz, where the kit's
/// reverb is set unless a plugin draws points of its own.
pub const DECAY: usize = 1;
/// How many decay times there are.
pub const TIMES: usize = 5;
pub const WANDER: usize = 6;
pub const FREEZE: usize = 7;
pub const MIX: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const BANDS: usize = 12;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
pub const TAIL: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// The shortest and longest a pitch can ring, in seconds.
const SECONDS: (f64, f64) = (0.1, 30.0);

// One of the five decay times: seconds to fall 60 dB at a pitch.
const fn decay(
    id: u32,
    key: &'static str,
    name: &'static str,
    seconds: f64,
    about: &'static str,
) -> Param {
    range(id, key, name, "Decay", (SECONDS.0, SECONDS.1, seconds), "s")
        .skew(3.0)
        .step(0.1)
        .decimals(1)
        .about(about)
}

pub struct KitRoom {
    rate: f32,
    reverb: Reverb,
    // What the room was last set to: it is set again only when a
    // setting has moved.
    set: Option<Room>,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    // The longest the room rings as it was last settled, for the host.
    tail_secs: f32,
    tail: f32,
}

impl Plugin for KitRoom {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Reverb;
    const INFO: &'static Info = &Info {
        name: "Kit Room",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's reverb, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-room",
        vst3_processor: [0x6FC5_0705, 0x4D65_F1F2, 0x71F6_E7E9, 0xACEA_B1EC],
        vst3_controller: [0x5360_B19B, 0x4FD5_2525, 0xE963_733F, 0xEE2F_9920],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 560),
        min_size: (615, 420),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "size", "Size", "Room", (25.0, 200.0, 100.0), "%")
            .decimals(0)
            .about("How big the room is: bigger, and its echoes are further apart and slower to gather"),
        decay(1, "decay_63", "63 Hz", 2.6, "How long the deep bass rings: seconds to fall 60 dB at 63 Hz"),
        decay(2, "decay_250", "250 Hz", 2.2, "How long the low middle rings: seconds to fall 60 dB at 250 Hz"),
        decay(3, "decay_1k", "1 kHz", 2.0, "How long the middle rings: seconds to fall 60 dB at 1 kHz"),
        decay(4, "decay_4k", "4 kHz", 1.6, "How long the presence rings: seconds to fall 60 dB at 4 kHz"),
        decay(5, "decay_16k", "16 kHz", 0.8, "How long the very top rings: seconds to fall 60 dB at 16 kHz. Short is a dark room"),
        range(6, "wander", "Wander", "Room", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How far the room's lines drift in length, slowly, which keeps a long tail from ringing at any one pitch"),
        toggle(7, "freeze", "Freeze", "Room", false)
            .about("Holds what is in the room for as long as it is on: nothing dies away and nothing new goes in"),
        kit::mix(8),
        kit::output_level(9),
        // Ids 10 to 12 are the meters'.
        kit::bypass(13),
        kit::level_match(14),
        kit::band_count(15),
        kit::band_border(16, 1),
        kit::band_border(17, 2),
        kit::band_border(18, 3),
        kit::band_border(19, 4),
        kit::band_border(20, 5),
        kit::band_mix(21, 1),
        kit::band_mix(22, 2),
        kit::band_mix(23, 3),
        kit::band_mix(24, 4),
        kit::band_mix(25, 5),
        kit::band_mix(26, 6),
    ];

    const METERS: &'static [Param] = &[
        meter(10, "level", "Out"),
        meter(11, "input", "In"),
        meter(12, "tail", "Tail"),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            reverb: Reverb::new(rate),
            set: None,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            tail_secs: 2.6,
            tail: 0.0,
        }
    }

    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    // Long enough for the longest-ringing pitch to fall 60 dB.
    fn tail(&self) -> u32 {
        (self.tail_secs * self.rate) as u32
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
        self.tail_secs = (0..TIMES).map(|k| at(DECAY + k)).fold(0.0, f32::max);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.reverb = Reverb::new(rate);
        self.set = None;
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.tail = 0.0;
    }

    fn reset(&mut self) {
        self.reverb.reset();
        self.bands.reset();
        self.tail = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        // The room is set once a block, and only when a setting has
        // moved: setting it works out sixteen filters.
        let secs: [f32; TIMES] = std::array::from_fn(|k| block.value(DECAY + k));
        let room = Room {
            size: block.value(SIZE) / 100.0,
            decay: secs.into(),
            wander: block.value(WANDER) / 100.0,
            frozen: block.on(FREEZE),
        };
        if self.set != Some(room) {
            self.reverb.set(&room);
            self.set = Some(room);
        }

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut rings = 0.0f32;
        for i in 0..block.frames() {
            let at = |ch: usize| block.input(ch).get(i).copied().unwrap_or(0.0);
            let ins = [at(0), at(1)];
            let (left, right) = self.reverb.next(ins[0], ins[1]);
            rings = rings.max(left.abs()).max(right.abs());
            let wet = [left, right];
            let mut outs = [0.0f32; 2];
            let (mut came, mut made) = (0.0, 0.0);
            for ch in 0..2 {
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, ins[ch], wet[ch]);
                came += ins[ch] * ins[ch];
                made += outs[ch] * outs[ch];
            }
            // Matched to what came in before the output trim, which
            // is the person's own on top. What it is matched to waits
            // as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.output.next(output) * self.matcher.next(came, made, matching);
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = out * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        // The room alone, before the Mix: what is ringing in it.
        block.meter(TAIL, to_fraction(rings));
    }
}

kit_vst3::export!(KitRoom);
kit_clap::export!(KitRoom);
