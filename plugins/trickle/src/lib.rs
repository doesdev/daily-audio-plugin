//! Trickle: a gate whose rhythm is a dripping tap that the sound fills.
//! How loud the sound is, is how much water runs into Shaw's tap (the
//! kit's faucet); every drop that falls opens the gate, for longer and
//! louder the bigger the drop. With plenty of water the drops fall
//! evenly, with less long short short, in pairs and never alike, so
//! how hard the part is played decides the rhythm it is cut to. The
//! tap is hurried or slowed so that its drops come at the Rate on
//! average, whatever the flow.

pub mod tap;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Follow, Match, Smooth};
pub use tap::{Asked, DROPS_SHOWN, Tap, height_of, hold_s, unrest_of};

// Indexes into PARAMS, for `Block`.
pub const RATE: usize = 0;
pub const LOUDER: usize = 1;
pub const QUIET: usize = 2;
pub const LOUD: usize = 3;
pub const SETTLE: usize = 4;
pub const OPEN: usize = 5;
pub const EDGE: usize = 6;
pub const CLOSED: usize = 7;
pub const WEIGHT: usize = 8;
pub const OUTPUT: usize = 9;
pub const MIX: usize = 10;
pub const BYPASS: usize = 11;
pub const MATCH: usize = 12;
pub const KEY: usize = 13;
pub const BANDS: usize = 14;
pub const KEY_OF: usize = 26;
pub const KEY_FROM: usize = 27;
pub const KEY_TO: usize = 28;
pub const KEY_HEAR: usize = 29;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const WATER: usize = 2;
pub const GATE: usize = 3;
pub const SWELL: usize = 4;
pub const FELL: usize = 5;
pub const HEARD: usize = 6;
pub const DROPS: usize = 7;
pub const SINCE: usize = 8;
pub const GAP: usize = 9;

// The Rate's choices, and how many quarter notes each is: Drip Feed's.
pub const QUARTER: usize = 0;
pub const EIGHTH: usize = 1;
pub const SIXTEENTH: usize = 3;
pub const RATES: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];

// What louder playing does to the tap.
pub const STEADIER: usize = 0;
pub const WILDER: usize = 1;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct Trickle {
    rate: f32,
    tap: Tap,
    follow: Follow,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

impl Plugin for Trickle {
    const CATEGORY: kit::Category = kit::Category::Modulation;
    const INFO: &'static Info = &Info {
        name: "Trickle",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A gate cut to the rhythm of a dripping tap that the sound itself fills",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.trickle",
        vst3_processor: [0xA0A6_6359, 0x6D93_FF43, 0xB135_4EE2, 0x0313_6B8E],
        vst3_controller: [0x6126_5CB7, 0x2C81_4F6B, 0xA101_8684, 0x6CDC_4A77],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 640),
        min_size: (615, 480),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        list(0, "rate", "Rate", "Tap", &["1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"], EIGHTH)
            .about("How often a drop falls on average, in notes of the song's tempo"),
        list(1, "louder", "Louder is", "Tap", &["Steadier", "Wilder"], STEADIER)
            .about("Steadier: the harder it is played, the more water runs and the more evenly the drops fall. Wilder: the other way round"),
        range(2, "quiet", "Quiet", "Water", (-72.0, 0.0, -36.0), "dB")
            .decimals(1)
            .about("At this level or under, the tap runs as it does for the quietest playing"),
        range(3, "loud", "Loud", "Water", (-60.0, 0.0, -12.0), "dB")
            .decimals(1)
            .about("At this level or over, the tap runs as it does for the loudest playing"),
        range(4, "settle", "Settle", "Water", (0.0, 4000.0, 500.0), "ms")
            .skew(3.0)
            .decimals(0)
            .about("How long the water takes to follow a change in how loud it is played"),
        range(5, "open", "Open", "Gate", (5.0, 485.0, 65.0), "ms")
            .skew(3.0)
            .decimals(1)
            .about("How long a drop of the usual size holds the gate open: a bigger drop holds it longer"),
        range(6, "edge", "Edge", "Gate", (0.5, 32.5, 4.5), "ms")
            .skew(3.0)
            .decimals(1)
            .about("How long the gate takes to open and to close, so that a cut does not click"),
        range(7, "closed", "Closed", "Gate", (-60.0, 0.0, -60.0), "dB")
            .decimals(1)
            .about("How much is let through between drops: -60 is nothing"),
        range(8, "weight", "Weight", "Gate", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How much louder a big drop lets the sound through than a small one"),
        range(9, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(10),
        kit::bypass(11),
        kit::level_match(12),
        kit::key(13),
        kit::band_count(14),
        kit::band_border(15, 1),
        kit::band_border(16, 2),
        kit::band_border(17, 3),
        kit::band_border(18, 4),
        kit::band_border(19, 5),
        kit::band_mix(20, 1),
        kit::band_mix(21, 2),
        kit::band_mix(22, 3),
        kit::band_mix(23, 4),
        kit::band_mix(24, 5),
        kit::band_mix(25, 6),
        kit::key_of(26),
        kit::key_from(27),
        kit::key_to(28),
        kit::key_hear(29),
        // Ids 40 to 49 are the meters'.
    ];

    // A sidechain: another track can be the water.
    const KEY_IN: u32 = 2;

    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "water", "Water").fraction(),
        meter(43, "gate", "Gate").fraction(),
        meter(44, "swell", "Drop").fraction(),
        meter(45, "fell", "Fell").fraction(),
        meter(46, "heard", "Heard").fraction(),
        meter(47, "drops", "Drops").fraction(),
        meter(48, "since", "Since").fraction(),
        meter(49, "gap", "Gap").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/drops.js",
            "text/javascript",
            include_str!("../ui/drops.js"),
        ),
    ];

    fn new() -> Self {
        // Made before anything plays, so that the first block does not
        // pay for the tap's table.
        kit_dsp::faucet::ready();
        let rate = 48_000.0;
        Self {
            rate,
            tap: Tap::new(rate as f64),
            follow: Follow::new(rate),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.tap = Tap::new(rate as f64);
        self.follow = Follow::new(rate);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
    }

    // Only a Mix by band is late: the tap answers the level as it is.
    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    // The longest a big drop holds the gate open.
    fn tail(&self) -> u32 {
        (tap::LONGEST_OPEN_S * self.rate as f64) as u32
    }

    fn reset(&mut self) {
        self.tap.reset();
        self.follow.reset();
        self.bands.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let asked = asked(block);
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            let followed = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, followed.raw);
            let water = followed.left.abs().max(followed.right.abs()) as f64;
            let gate = self.tap.next(water, &asked) as f32;
            let output = self.output.next(output);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                let dry = ins[ch];
                *out = self.bands.next(ch, dry, dry * gate);
                came += self.matcher.came(ch, dry);
                made += self.matcher.made(ch, *out);
            }
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = match hearing {
                    true => [followed.left, followed.right][ch],
                    false => out * gain,
                };
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        let shown = self.tap.shown();
        block.meter(WATER, shown.water);
        block.meter(GATE, shown.gate);
        block.meter(SWELL, shown.swell);
        block.meter(FELL, shown.fell);
        block.meter(HEARD, shown.heard);
        block.meter(DROPS, shown.drops);
        block.meter(SINCE, shown.since);
        block.meter(GAP, shown.gap);
    }
}

// The settings as the tap takes them, for this block.
fn asked(block: &Block) -> Asked {
    let bpm = block
        .transport
        .tempo
        .unwrap_or(kit::round::OWN_TEMPO)
        .max(1.0);
    Asked {
        beat_s: RATES[block.choice(RATE).min(RATES.len() - 1)] * 60.0 / bpm,
        steadier: block.choice(LOUDER) == STEADIER,
        quiet_db: block.value(QUIET) as f64,
        loud_db: block.value(LOUD) as f64,
        settle_ms: block.value(SETTLE) as f64,
        open_ms: block.value(OPEN) as f64,
        edge_ms: block.value(EDGE) as f64,
        closed: match block.value(CLOSED) <= -60.0 {
            true => 0.0,
            false => db_to_gain(block.value(CLOSED)) as f64,
        },
        weight: block.value(WEIGHT) as f64 / 100.0,
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block
        .key(ch)
        .map_or(0.0, |buf| buf.get(i).copied().unwrap_or(0.0))
}

// Sample `i` of input `ch`; a mono input answers for both sides.
#[inline]
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Trickle);
kit_clap::export!(Trickle);
